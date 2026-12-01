import { useState, useEffect, useRef, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { AppOptionItem, SystemAppItem } from '../types';
import { Monitor, Plus, Trash2, Shield, CheckSquare, Activity, HelpCircle, ChevronDown, ChevronUp, Sparkles, RefreshCw } from 'lucide-react';

interface AppRulesViewProps {
  appOptions: AppOptionItem[];
  onChange: (options: AppOptionItem[]) => void;
}

export const AppRulesView: React.FC<AppRulesViewProps> = ({
  appOptions = [],
  onChange,
}) => {
  const [newAppName, setNewAppName] = useState('');
  const [newAscii, setNewAscii] = useState(true);
  const [newInline, setNewInline] = useState(true);

  // 动态实时探测运行中的 GUI 桌面应用
  const [systemApps, setSystemApps] = useState<SystemAppItem[]>([]);
  const [scanningApps, setScanningApps] = useState(false);
  const [actionNotice, setActionNotice] = useState<string | null>(null);
  const [webview2TipApp, setWebview2TipApp] = useState<string | null>(null);
  const [showGuide, setShowGuide] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  const refreshRunningApps = useCallback(() => {
    setScanningApps(true);
    invoke<SystemAppItem[]>('get_system_applications')
      .then((res) => {
        if (res) {
          setSystemApps(res);
        }
      })
      .catch((err) => console.warn('Failed to detect system applications:', err))
      .finally(() => setScanningApps(false));
  }, []);

  useEffect(() => {
    refreshRunningApps();
    const handleFocus = () => refreshRunningApps();
    window.addEventListener('focus', handleFocus);
    return () => window.removeEventListener('focus', handleFocus);
  }, [refreshRunningApps]);

  const showNotice = (msg: string) => {
    setActionNotice(msg);
    setTimeout(() => setActionNotice(null), 4000);
  };

  const handlePickAppName = (appName: string, label?: string, isWebview2?: boolean) => {
    setNewAppName(appName);
    setWebview2TipApp(isWebview2 ? appName : null);
    inputRef.current?.focus();
    const exists = appOptions.some((a) => a.app_name.toLowerCase() === appName.toLowerCase());
    if (isWebview2) {
      showNotice(`提示：「${appName}」基于 Edge WebView2 内核，输入框实际运行在 msedgewebview2.exe 中（详见下方说明）`);
    } else if (exists) {
      showNotice(`「${label || appName}」(${appName}) 已存在于下方规则列表中，可直接修改或删除`);
    } else {
      showNotice(`已填入「${appName}」，确认默认中英文与预编辑选项后点击「添加应用规则」或按 Enter 即可加入`);
    }
  };

  const handleAdd = () => {
    let name = newAppName.trim();
    if (!name) return;
    // 在 Windows 下若未包含扩展名自动规范补全 .exe
    if (!name.includes('.')) {
      name += '.exe';
    }

    if (appOptions.some((a) => a.app_name.toLowerCase() === name.toLowerCase())) {
      showNotice(`已存在应用 “${name}” 的配置规则`);
      return;
    }

    onChange([
      { app_name: name, ascii_mode: newAscii, inline_preedit: newInline },
      ...appOptions,
    ]);
    setNewAppName('');
    showNotice(`已成功添加「${name}」专属规则！点击顶部「保存并部署」即可生效`);
  };

  const handleDelete = (name: string) => {
    onChange(appOptions.filter((a) => a.app_name !== name));
    showNotice(`已移除应用「${name}」专属规则`);
  };

  const handleToggle = (name: string, field: 'ascii_mode' | 'inline_preedit') => {
    onChange(
      appOptions.map((a) => (a.app_name === name ? { ...a, [field]: !a[field] } : a))
    );
  };

  const handleBatchToggleAscii = (val: boolean) => {
    onChange(appOptions.map((a) => ({ ...a, ascii_mode: val })));
    showNotice(val ? '已将所有专属应用设为默认英文' : '已将所有专属应用设为保持中文');
  };

  const handleBatchToggleInline = (val: boolean) => {
    onChange(appOptions.map((a) => ({ ...a, inline_preedit: val })));
    showNotice(val ? '已将所有专属应用开启行内预编辑' : '已将所有专属应用设为框内预编辑');
  };

  const allAscii = appOptions.length > 0 && appOptions.every((a) => a.ascii_mode);
  const boxPreeditCount = appOptions.filter((a) => !a.inline_preedit).length;

  const toggleAllAscii = () => {
    handleBatchToggleAscii(!allAscii);
  };

  const handleClearAll = () => {
    if (confirm('确定要清空所有应用程序的专属规则吗？清空后所有应用将遵循小狼毫全局设置。')) {
      onChange([]);
      showNotice('已清空全部专属应用规则');
    }
  };

  const quickPresets = [
    { name: 'cmd.exe', label: 'CMD' },
    { name: 'powershell.exe', label: 'PowerShell' },
    { name: 'windowsterminal.exe', label: 'Windows Terminal' },
    { name: 'code.exe', label: 'VS Code' },
    { name: 'chrome.exe', label: 'Chrome' },
    { name: 'firefox.exe', label: 'Firefox' },
    { name: 'nvim-qt.exe', label: 'Neovim' },
  ];

  // 当前在后台/前台真实运行的 GUI 应用
  const runningApps = systemApps.filter((a) => a.is_running);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '22px' }}>
      <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '10px', fontSize: '18px', fontWeight: 800, color: 'var(--text-main)', marginBottom: '8px' }}>
          <Monitor size={22} color="#38bdf8" />
          <span>特定应用程序专属行为规则（app_options）</span>
        </div>

        <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '16px' }}>
          为不同的软件（如终端、编辑器、浏览器）单独设定进入时是默认中文还是默认英文模式，以及是否开启行内预编辑。当前共有 <strong style={{ color: '#38bdf8' }}>{appOptions.length}</strong> 个应用专属规则。
        </p>

        {/* 临时提示横幅 */}
        {actionNotice && (
          <div
            style={{
              padding: '10px 14px',
              borderRadius: '8px',
              backgroundColor: 'rgba(56, 189, 248, 0.15)',
              border: '1px solid rgba(56, 189, 248, 0.4)',
              color: '#38bdf8',
              fontSize: '13px',
              fontWeight: 600,
              marginBottom: '16px',
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
            }}
          >
            <Sparkles size={16} />
            <span>{actionNotice}</span>
          </div>
        )}

        {/* 实时智能探测：当前桌面正在运行的 GUI 应用（点击即输入） */}
        <div
          style={{
            padding: '12px 16px',
            borderRadius: '10px',
            backgroundColor: 'rgba(52, 211, 153, 0.08)',
            border: '1px solid rgba(52, 211, 153, 0.25)',
            marginBottom: '16px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '8px', marginBottom: runningApps.length > 0 ? '10px' : '0' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
              <Activity size={15} color="#34d399" />
              <span style={{ fontSize: '12px', fontWeight: 700, color: '#34d399' }}>
                {scanningApps
                  ? '正在后台探测当前运行的 GUI 桌面应用...'
                  : runningApps.length > 0
                  ? `实时探测到当前运行的 GUI 软件（${runningApps.length} 个，点击即填入输入框）：`
                  : '暂未探测到其他正在运行的 GUI 窗口应用'}
              </span>
            </div>
            <button
              type="button"
              onClick={refreshRunningApps}
              disabled={scanningApps}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '4px',
                fontSize: '11px',
                fontWeight: 600,
                padding: '3px 9px',
                borderRadius: '6px',
                backgroundColor: 'rgba(52, 211, 153, 0.14)',
                border: '1px solid rgba(52, 211, 153, 0.35)',
                color: '#34d399',
                cursor: scanningApps ? 'not-allowed' : 'pointer',
              }}
              title="重新扫描当前桌面正在运行的 GUI 软件"
            >
              <RefreshCw size={12} className={scanningApps ? 'spin' : ''} />
              <span>刷新探测</span>
            </button>
          </div>

          {runningApps.length > 0 && (
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
              {runningApps.map((app) => {
                const exists = appOptions.some((a) => a.app_name.toLowerCase() === app.name.toLowerCase());
                const isSelected = newAppName.trim().toLowerCase() === app.name.toLowerCase();
                return (
                  <button
                    key={app.name}
                    type="button"
                    onClick={() => handlePickAppName(app.name, app.display_name, app.is_webview2)}
                    style={{
                      display: 'inline-flex',
                      alignItems: 'center',
                      gap: '6px',
                      fontSize: '12px',
                      fontWeight: 600,
                      padding: '5px 10px',
                      borderRadius: '6px',
                      backgroundColor: isSelected
                        ? 'rgba(52, 211, 153, 0.22)'
                        : exists
                        ? 'rgba(56, 189, 248, 0.12)'
                        : 'var(--bg-elevated)',
                      border: isSelected
                        ? '1px solid #34d399'
                        : exists
                        ? '1px solid rgba(56, 189, 248, 0.5)'
                        : '1px solid var(--border)',
                      color: isSelected ? '#34d399' : exists ? '#38bdf8' : 'var(--text-main)',
                      cursor: 'pointer',
                      transition: 'all 0.15s ease',
                    }}
                    title={app.window_title ? `窗口标题: ${app.window_title}\n进程名: ${app.name}${app.is_webview2 ? '\n内核: WebView2（实际输入宿主为 msedgewebview2.exe）' : ''}\n点击填入输入框` : `进程名: ${app.name}\n点击填入输入框`}
                  >
                    <span style={{ width: '7px', height: '7px', borderRadius: '50%', backgroundColor: '#34d399', flexShrink: 0 }} />
                    <span>{app.display_name}</span>
                    <span className="mono" style={{ fontSize: '11px', color: 'var(--text-dim)' }}>({app.name})</span>
                    {app.is_webview2 && (
                      <span style={{ fontSize: '10px', padding: '1px 5px', borderRadius: '4px', backgroundColor: 'rgba(251, 191, 36, 0.16)', color: '#fbbf24' }}>
                        WebView2
                      </span>
                    )}
                    {exists && <span style={{ fontSize: '11px', color: '#38bdf8', fontWeight: 700 }}>已配置</span>}
                  </button>
                );
              })}
            </div>
          )}
        </div>

        {/* WebView2 应用机制特别提示 */}
        {webview2TipApp && (
          <div
            style={{
              padding: '12px 16px',
              borderRadius: '10px',
              backgroundColor: 'rgba(251, 191, 36, 0.12)',
              border: '1px solid rgba(251, 191, 36, 0.38)',
              color: '#fbbf24',
              fontSize: '12.5px',
              lineHeight: '1.6',
              marginBottom: '16px',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              flexWrap: 'wrap',
              gap: '10px',
            }}
          >
            <div style={{ flex: 1, minWidth: '280px' }}>
              <strong>WebView2 应用提示：</strong>
              检测到 <code className="mono">{webview2TipApp}</code> 使用微软 Edge WebView2 渲染网页编辑区，受小狼毫底层进程名识别机制限制，输入焦点实际位于子进程 <code className="mono">msedgewebview2.exe</code> 中，仅配置 <code className="mono">{webview2TipApp}</code> 可能无法触发默认英文。若改为配置 <code className="mono">msedgewebview2.exe</code> 可生效，但会<strong>同时作用于所有 WebView2 应用</strong>（如 Win11 搜索栏、Tauri 应用等）。
            </div>
            <button
              type="button"
              onClick={() => {
                setNewAppName('msedgewebview2.exe');
                setWebview2TipApp(null);
                inputRef.current?.focus();
                showNotice('已改填为 msedgewebview2.exe（注意：将对所有 WebView2 应用生效）');
              }}
              style={{
                padding: '6px 12px',
                borderRadius: '6px',
                backgroundColor: 'rgba(251, 191, 36, 0.2)',
                border: '1px solid rgba(251, 191, 36, 0.5)',
                color: '#fde68a',
                fontSize: '12px',
                fontWeight: 700,
                cursor: 'pointer',
                flexShrink: 0,
              }}
            >
              改填 msedgewebview2.exe
            </button>
          </div>
        )}

        {/* 添加新应用规则栏 */}
        <div
          style={{
            display: 'flex',
            flexWrap: 'wrap',
            gap: '14px',
            alignItems: 'center',
            padding: '16px 20px',
            borderRadius: '12px',
            backgroundColor: 'var(--bg-tertiary)',
            border: '1px solid var(--border)',
            marginBottom: '18px',
          }}
        >
          <div style={{ flex: 1, minWidth: '240px' }}>
            <input
              ref={inputRef}
              type="text"
              list="system-apps-datalist"
              placeholder="点击上方运行中应用自动填入，或输入应用程序名 (如: wt.exe)"
              value={newAppName}
              onChange={(e) => setNewAppName(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') handleAdd();
              }}
              className="mono"
              style={{
                width: '100%',
                padding: '10px 14px',
                borderRadius: '8px',
                backgroundColor: 'var(--bg-elevated)',
                color: 'var(--text-main)',
                border: '1px solid var(--border)',
                fontSize: '14px',
                outline: 'none',
              }}
            />
            <datalist id="system-apps-datalist">
              {systemApps.map((app) => (
                <option key={app.name} value={app.name}>
                  {app.display_name} ({app.name}){app.is_running ? ' [当前运行中]' : ''}
                </option>
              ))}
            </datalist>
          </div>

          <label style={{ display: 'flex', alignItems: 'center', gap: '8px', fontSize: '14px', color: 'var(--text-main)', cursor: 'pointer', fontWeight: 600 }}>
            <input
              type="checkbox"
              checked={newAscii}
              onChange={(e) => setNewAscii(e.target.checked)}
              style={{ accentColor: '#38bdf8', width: '18px', height: '18px' }}
            />
            默认英文 (ascii_mode)
          </label>

          <label style={{ display: 'flex', alignItems: 'center', gap: '8px', fontSize: '13px', color: 'var(--text-main)', fontWeight: 600 }}>
            <span>预编辑模式:</span>
            <select
              value={newInline ? 'inline' : 'box'}
              onChange={(e) => setNewInline(e.target.value === 'inline')}
              style={{
                padding: '7px 10px',
                borderRadius: '8px',
                backgroundColor: 'var(--bg-elevated)',
                color: newInline ? '#34d399' : '#fbbf24',
                border: '1px solid var(--border)',
                fontSize: '13px',
                fontWeight: 600,
                outline: 'none',
                cursor: 'pointer',
              }}
            >
              <option value="inline">行内跟随光标（推荐）</option>
              <option value="box">候选框内顶部显示</option>
            </select>
          </label>

          <button
            type="button"
            onClick={handleAdd}
            className="btn-primary"
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: '6px',
              padding: '10px 20px',
              borderRadius: '8px',
              fontSize: '14px',
              cursor: 'pointer',
            }}
          >
            <Plus size={16} /> 添加应用规则
          </button>
        </div>

        {/* 快速推荐按钮 */}
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '16px' }}>
          <span style={{ fontSize: '12px', color: '#94a3b8', fontWeight: 600 }}>快速填入常用应用:</span>
          {quickPresets.map((p) => {
            const exists = appOptions.some((a) => a.app_name.toLowerCase() === p.name.toLowerCase());
            return (
              <button
                key={p.name}
                type="button"
                onClick={() => handlePickAppName(p.name, p.label)}
                style={{
                  fontSize: '12px',
                  fontWeight: 600,
                  padding: '4px 10px',
                  borderRadius: '6px',
                  backgroundColor: exists ? 'rgba(56, 189, 248, 0.1)' : 'var(--bg-tertiary)',
                  border: exists ? '1px solid rgba(56, 189, 248, 0.4)' : '1px solid var(--border)',
                  color: exists ? '#38bdf8' : 'var(--text-muted)',
                  cursor: 'pointer',
                }}
              >
                {p.label} {exists && '(已添加)'}
              </button>
            );
          })}
        </div>

        {/* 实用指南折叠栏 */}
        <div
          style={{
            padding: '12px 16px',
            borderRadius: '10px',
            backgroundColor: 'var(--bg-tertiary)',
            border: '1px solid var(--border)',
            marginBottom: '18px',
          }}
        >
          <div
            onClick={() => setShowGuide(!showGuide)}
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              cursor: 'pointer',
              userSelect: 'none',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', fontSize: '13px', fontWeight: 700, color: '#38bdf8' }}>
              <HelpCircle size={16} />
              <span>💡 实用指南：如何获取进程名与避免字符跑进候选框？</span>
            </div>
            {showGuide ? <ChevronUp size={16} color="var(--text-dim)" /> : <ChevronDown size={16} color="var(--text-dim)" />}
          </div>

          {showGuide && (
            <div style={{ marginTop: '10px', fontSize: '12px', color: 'var(--text-muted)', lineHeight: '1.7', borderTop: '1px solid var(--border-light)', paddingTop: '10px' }}>
              <p style={{ margin: '4px 0' }}>
                <strong>1. 实时智能探测（无需手动找文件名）：</strong>
                打开目标软件后切换回 WeaselTune，上方绿色区块会自动探测并列出所有正在运行的桌面 GUI 软件，点击任意胶囊即可将其进程名自动填入输入框。
              </p>
              <p style={{ margin: '4px 0' }}>
                <strong>2. 行内预编辑说明：</strong>
                保持勾选「行内预编辑 (inline_preedit)」，输入的拼音字符会留在光标编辑区内（推荐所有现代浏览器、IDE、聊天软件开启）；仅在少数老旧命令行或不支持光标跟随的程序上才需要取消勾选。
              </p>
              <p style={{ margin: '4px 0' }}>
                <strong>3. 输入框自动补全与任务管理器查询：</strong>
                直接输入软件前缀（如 <code style={{ color: '#38bdf8' }}>code</code>）会触发下拉联想且自动补全 <code style={{ color: '#38bdf8' }}>.exe</code>；也可按 <code style={{ color: '#38bdf8' }}>Ctrl + Shift + Esc</code> 在任务管理器「详细信息」中查看进程名称。
              </p>
            </div>
          )}
        </div>

        {/* 批量操作工具栏 */}
        {appOptions.length > 0 && (
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              flexWrap: 'wrap',
              gap: '12px',
              padding: '10px 16px',
              borderRadius: '8px',
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              marginBottom: '14px',
              fontSize: '13px',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '14px', flexWrap: 'wrap' }}>
              <span style={{ color: 'var(--text-muted)', fontWeight: 600 }}>
                已配置 <strong style={{ color: '#38bdf8' }}>{appOptions.length}</strong> 款应用
              </span>
              <span style={{ color: 'var(--border)' }}>|</span>

              {/* 英文模式一键全选/全取消 */}
              <button
                type="button"
                onClick={toggleAllAscii}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: '6px',
                  padding: '5px 12px',
                  borderRadius: '6px',
                  fontSize: '12px',
                  fontWeight: 600,
                  backgroundColor: allAscii ? 'rgba(56, 189, 248, 0.2)' : 'var(--bg-elevated)',
                  color: allAscii ? '#38bdf8' : 'var(--text-muted)',
                  border: allAscii ? '1px solid #38bdf8' : '1px solid var(--border)',
                  cursor: 'pointer',
                  transition: 'all 0.15s ease',
                }}
              >
                <CheckSquare size={13} color={allAscii ? '#38bdf8' : '#94a3b8'} />
                <span>英文模式 (ascii): {allAscii ? '全选 (开)' : '全选 (关)'}</span>
              </button>

              {/* 检测到存在强制框内预编辑的应用时，提供一键安全恢复按钮 */}
              {boxPreeditCount > 0 && (
                <button
                  type="button"
                  onClick={() => handleBatchToggleInline(true)}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: '6px',
                    padding: '5px 12px',
                    borderRadius: '6px',
                    fontSize: '12px',
                    fontWeight: 600,
                    backgroundColor: 'rgba(251, 191, 36, 0.16)',
                    color: '#fbbf24',
                    border: '1px solid rgba(251, 191, 36, 0.45)',
                    cursor: 'pointer',
                    transition: 'all 0.15s ease',
                  }}
                >
                  <CheckSquare size={13} color="#fbbf24" />
                  <span>一键恢复全部行内预编辑（当前有 {boxPreeditCount} 个设为框内显示）</span>
                </button>
              )}
            </div>

            <button
              type="button"
              onClick={handleClearAll}
              style={{
                padding: '4px 12px',
                borderRadius: '6px',
                fontSize: '12px',
                fontWeight: 600,
                backgroundColor: 'rgba(239, 68, 68, 0.12)',
                color: '#f87171',
                border: '1px solid rgba(239, 68, 68, 0.3)',
                cursor: 'pointer',
              }}
            >
              清空全部规则
            </button>
          </div>
        )}

        {/* 规则数据表格 */}
        <div
          style={{
            maxHeight: '480px',
            overflowY: 'auto',
            border: '1px solid var(--border)',
            borderRadius: '12px',
            backgroundColor: 'var(--bg-primary)',
          }}
        >
          <table style={{ width: '100%', borderCollapse: 'collapse', textAlign: 'left', fontSize: '14px' }}>
            <thead>
              <tr style={{ backgroundColor: 'var(--bg-tertiary)', borderBottom: '1px solid var(--border)', color: 'var(--text-muted)' }}>
                <th style={{ padding: '14px 18px', width: '38%', fontWeight: 700 }}>应用程序名 (.exe)</th>
                <th style={{ padding: '14px 18px', width: '26%', fontWeight: 700, textAlign: 'center' }}>
                  <div style={{ display: 'inline-flex', alignItems: 'center', gap: '8px' }}>
                    <span>默认英文 (ascii_mode)</span>
                  </div>
                </th>
                <th style={{ padding: '14px 18px', width: '26%', fontWeight: 700, textAlign: 'center' }}>
                  <div style={{ display: 'inline-flex', alignItems: 'center', gap: '8px' }}>
                    <span>行内预编辑 (inline_preedit)</span>
                  </div>
                </th>
                <th style={{ padding: '14px 18px', width: '10%', fontWeight: 700, textAlign: 'center' }}>操作</th>
              </tr>
            </thead>
            <tbody>
              {appOptions.map((item) => (
                <tr
                  key={item.app_name}
                  style={{ borderBottom: '1px solid var(--border-light)', transition: 'background-color 0.15s ease' }}
                >
                  {/* 应用名称 */}
                  <td style={{ padding: '12px 18px' }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                      <Shield size={16} color="#38bdf8" />
                      <span className="mono" style={{ color: 'var(--text-main)', fontWeight: 600 }}>
                        {item.app_name}
                      </span>
                    </div>
                  </td>

                  {/* 默认英文勾选 */}
                  <td style={{ padding: '12px 18px', textAlign: 'center' }}>
                    <label style={{ display: 'inline-flex', alignItems: 'center', gap: '6px', cursor: 'pointer' }}>
                      <input
                        type="checkbox"
                        checked={item.ascii_mode}
                        onChange={() => handleToggle(item.app_name, 'ascii_mode')}
                        style={{ accentColor: '#38bdf8', width: '18px', height: '18px', cursor: 'pointer' }}
                      />
                      <span style={{ fontSize: '13px', color: item.ascii_mode ? '#38bdf8' : '#94a3b8' }}>
                        {item.ascii_mode ? '默认英文' : '保持中文'}
                      </span>
                    </label>
                  </td>

                  {/* 行内预编辑选择 */}
                  <td style={{ padding: '12px 18px', textAlign: 'center' }}>
                    <select
                      value={item.inline_preedit ? 'inline' : 'box'}
                      onChange={(e) => {
                        const wantInline = e.target.value === 'inline';
                        if (wantInline !== item.inline_preedit) {
                          handleToggle(item.app_name, 'inline_preedit');
                        }
                      }}
                      style={{
                        padding: '5px 10px',
                        borderRadius: '6px',
                        backgroundColor: item.inline_preedit ? 'rgba(52, 211, 153, 0.12)' : 'rgba(251, 191, 36, 0.14)',
                        color: item.inline_preedit ? '#34d399' : '#fbbf24',
                        border: item.inline_preedit ? '1px solid rgba(52, 211, 153, 0.35)' : '1px solid rgba(251, 191, 36, 0.45)',
                        fontSize: '12px',
                        fontWeight: 600,
                        outline: 'none',
                        cursor: 'pointer',
                      }}
                    >
                      <option value="inline">行内跟随光标（默认）</option>
                      <option value="box">框内显示拼音</option>
                    </select>
                  </td>

                  {/* 删除 */}
                  <td style={{ padding: '12px 18px', textAlign: 'center' }}>
                    <button
                      onClick={() => handleDelete(item.app_name)}
                      style={{
                        background: 'transparent',
                        border: 'none',
                        color: '#f43f5e',
                        cursor: 'pointer',
                        padding: '6px',
                      }}
                      title="删除规则"
                    >
                      <Trash2 size={18} />
                    </button>
                  </td>
                </tr>
              ))}
              {appOptions.length === 0 && (
                <tr>
                  <td colSpan={4} style={{ padding: '50px', textAlign: 'center', color: '#94a3b8' }}>
                    暂无特定应用规则，可点击上方实时探测到的应用或快捷按钮填入
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
};
