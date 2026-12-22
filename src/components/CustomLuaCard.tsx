import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CustomLuaScriptItem } from '../types';
import { Code2, Plus, Trash2, Edit3, ExternalLink, X, Save, Sparkles } from 'lucide-react';

interface CustomLuaCardProps {
  userDir?: string;
  scripts: CustomLuaScriptItem[];
  onChange: (scripts: CustomLuaScriptItem[]) => void;
  onRefresh?: () => Promise<void>;
}

const LUA_TEMPLATES: Record<
  string,
  { name: string; component_type: string; description: string; content: string }
> = {
  jt_zt_date: {
    name: 'jt_zt_date',
    component_type: 'translator',
    description: '快捷日期：输入 jt 出今天，zt 出昨天，mt 出明天（示例来自 Issue #5）',
    content: `-- 快捷日期：输入 jt 出今天，zt 出昨天，mt 出明天
local M = {}

local function yield_date(seg, text, comment)
    local cand = Candidate("", seg.start, seg._end, text, comment)
    -- 设为最高权重（同 calc_translator），确保始终排在候选列表首位
    cand.quality = 99999
    yield(cand)
end

local function date_offset(days)
    return os.time() + days * 86400
end

function M.func(input, seg)
    if input == "jt" then
        local t = date_offset(0)
        yield_date(seg, os.date("%Y-%m-%d", t), " 今天")
        yield_date(seg, os.date("%Y年%m月%d日", t), " 今天")
    elseif input == "zt" then
        local t = date_offset(-1)
        yield_date(seg, os.date("%Y-%m-%d", t), " 昨天")
        yield_date(seg, os.date("%Y年%m月%d日", t), " 昨天")
    elseif input == "mt" then
        local t = date_offset(1)
        yield_date(seg, os.date("%Y-%m-%d", t), " 明天")
        yield_date(seg, os.date("%Y年%m月%d日", t), " 明天")
    end
end

return M
`,
  },
  blank_translator: {
    name: 'my_translator',
    component_type: 'translator',
    description: '自定义 Translator 翻译器空白模板',
    content: `-- 自定义 Translator 翻译器
local M = {}

function M.func(input, seg)
    if input == "hello" then
        local cand = Candidate("", seg.start, seg._end, "你好世界", " 自定义")
        cand.quality = 99999
        yield(cand)
    end
end

return M
`,
  },
  blank_filter: {
    name: 'my_filter',
    component_type: 'filter',
    description: '自定义 Filter 候选词滤镜空白模板',
    content: `-- 自定义 Filter 候选词滤镜
local M = {}

function M.func(input, env)
    for cand in input:iter() do
        yield(cand)
    end
end

return M
`,
  },
};

const COMP_LABEL: Record<string, { label: string; color: string }> = {
  translator: { label: 'translator (翻译器)', color: '#38bdf8' },
  filter: { label: 'filter (滤镜)', color: '#a78bfa' },
  processor: { label: 'processor (处理器)', color: '#34d399' },
  segmentor: { label: 'segmentor (切分器)', color: '#fbbf24' },
};

export const CustomLuaCard: React.FC<CustomLuaCardProps> = ({
  userDir,
  scripts,
  onChange,
  onRefresh,
}) => {
  const [modalOpen, setModalOpen] = useState(false);
  const [editingExisting, setEditingExisting] = useState(false);
  const [scriptName, setScriptName] = useState('');
  const [componentType, setComponentType] = useState('translator');
  const [description, setDescription] = useState('');
  const [content, setContent] = useState('');
  const [enabled, setEnabled] = useState(true);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [validationResult, setValidationResult] = useState<{
    valid: boolean;
    errors: string[];
    warnings: string[];
  } | null>(null);
  const [checkingSyntax, setCheckingSyntax] = useState(false);

  const flashNotice = (msg: string) => {
    setNotice(msg);
    setTimeout(() => setNotice(null), 4000);
  };

  const runSyntaxCheck = async (code = content, type = componentType) => {
    setCheckingSyntax(true);
    try {
      const res = await invoke<{ valid: boolean; errors: string[]; warnings: string[] }>(
        'validate_custom_lua_script',
        { content: code, componentType: type }
      );
      setValidationResult(res);
      return res;
    } catch (err: any) {
      const fallback = { valid: false, errors: [String(err)], warnings: [] };
      setValidationResult(fallback);
      return fallback;
    } finally {
      setCheckingSyntax(false);
    }
  };

  const openNewWithTemplate = (tplKey: keyof typeof LUA_TEMPLATES) => {
    const tpl = LUA_TEMPLATES[tplKey];
    setEditingExisting(false);
    setScriptName(tpl.name);
    setComponentType(tpl.component_type);
    setDescription(tpl.description);
    setContent(tpl.content);
    setEnabled(true);
    setValidationResult(null);
    setModalOpen(true);
  };

  const openEditScript = async (item: CustomLuaScriptItem) => {
    if (!userDir) return;
    try {
      const code = await invoke<string>('read_custom_lua_script', {
        userDir,
        fileName: item.file_name,
      });
      setEditingExisting(true);
      setScriptName(item.name);
      setComponentType(item.component_type || 'translator');
      setDescription(item.description || '');
      setContent(code);
      setEnabled(item.enabled);
      setValidationResult(null);
      setModalOpen(true);
    } catch (err: any) {
      flashNotice(`读取脚本失败: ${err?.toString() || err}`);
    }
  };

  const handleSaveModal = async () => {
    if (!userDir) return;
    if (!scriptName.trim()) {
      flashNotice('请先填写脚本名称（仅限英文字母、数字、下划线或短横线）');
      return;
    }
    const check = await runSyntaxCheck(content, componentType);
    if (!check.valid) {
      return;
    }
    setSaving(true);
    try {
      const saved = await invoke<CustomLuaScriptItem>('save_custom_lua_script', {
        userDir,
        name: scriptName.trim(),
        content,
        componentType,
        enabled,
        description: description.trim(),
      });
      const next = [...scripts];
      const idx = next.findIndex((s) => s.name === saved.name);
      if (idx >= 0) {
        next[idx] = saved;
      } else {
        next.push(saved);
      }
      onChange(next);
      setModalOpen(false);
      flashNotice(`已保存 lua/custom/${saved.file_name}，点击右上角「保存并重新部署」挂载生效`);
      if (onRefresh) await onRefresh();
    } catch (err: any) {
      flashNotice(`保存 Lua 脚本失败: ${err?.toString() || err}`);
    } finally {
      setSaving(false);
    }
  };

  const handleToggle = (name: string, nextEnabled: boolean) => {
    onChange(scripts.map((s) => (s.name === name ? { ...s, enabled: nextEnabled } : s)));
  };

  const handleTypeChange = (name: string, nextType: string) => {
    onChange(scripts.map((s) => (s.name === name ? { ...s, component_type: nextType } : s)));
  };

  const handleDelete = async (item: CustomLuaScriptItem) => {
    if (!userDir) return;
    if (!window.confirm(`确定要删除自定义 Lua 脚本「${item.file_name}」吗？此操作无法撤销。`)) return;
    try {
      await invoke('delete_custom_lua_script', { userDir, fileName: item.file_name });
      onChange(scripts.filter((s) => s.name !== item.name));
      flashNotice(`已删除 ${item.file_name}`);
      if (onRefresh) await onRefresh();
    } catch (err: any) {
      flashNotice(`删除失败: ${err?.toString() || err}`);
    }
  };

  return (
    <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          marginBottom: '8px',
          flexWrap: 'wrap',
          gap: '10px',
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: '10px',
            fontSize: '17px',
            fontWeight: 700,
            color: 'var(--text-main)',
          }}
        >
          <Code2 size={20} color="#a78bfa" />
          <span>自定义 Lua 脚本管理与挂载</span>
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
          <button
            type="button"
            onClick={() => openNewWithTemplate('jt_zt_date')}
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '5px',
              padding: '6px 12px',
              borderRadius: '7px',
              fontSize: '12px',
              fontWeight: 600,
              backgroundColor: 'rgba(167, 139, 250, 0.14)',
              border: '1px solid rgba(167, 139, 250, 0.4)',
              color: '#c4b5fd',
              cursor: 'pointer',
            }}
          >
            <Sparkles size={13} /> 示例: jt/zt 日期脚本
          </button>
          <button
            type="button"
            onClick={() => openNewWithTemplate('blank_translator')}
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '5px',
              padding: '6px 12px',
              borderRadius: '7px',
              fontSize: '12px',
              fontWeight: 600,
              backgroundColor: '#0284c7',
              border: 'none',
              color: '#fff',
              cursor: 'pointer',
            }}
          >
            <Plus size={14} /> 新建 Lua 脚本
          </button>
        </div>
      </div>

      <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '14px', lineHeight: 1.6 }}>
        所有自定义脚本均存放在 <code className="mono" style={{ color: '#a78bfa' }}>lua/custom/</code> 目录，
        保存并部署时自动通过 <code className="mono" style={{ color: '#38bdf8' }}>lua_&lt;类型&gt;@*custom.&lt;脚本名&gt;</code>{' '}
        补丁挂载到当前启用方案中。<strong style={{ color: '#34d399' }}>与方案自带 lua 完全隔离</strong>，升级方案或调整皮肤都不会被覆盖。
      </p>

      {notice && (
        <div
          style={{
            marginBottom: '14px',
            padding: '8px 12px',
            borderRadius: '8px',
            backgroundColor: 'rgba(167, 139, 250, 0.15)',
            border: '1px solid rgba(167, 139, 250, 0.4)',
            color: '#c4b5fd',
            fontSize: '12px',
            fontWeight: 600,
          }}
        >
          {notice}
        </div>
      )}

      {scripts.length === 0 ? (
        <div
          style={{
            padding: '20px',
            borderRadius: '10px',
            border: '1px dashed var(--border)',
            textAlign: 'center',
            fontSize: '12px',
            color: 'var(--text-dim)',
          }}
        >
          暂未添加自定义 Lua 脚本。可点击右上角「示例: jt/zt 日期脚本」快速体验，或点击「新建 Lua 脚本」编写/粘贴自己的脚本。
        </div>
      ) : (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
          {scripts.map((item) => {
            const meta = COMP_LABEL[item.component_type] || COMP_LABEL.translator;
            return (
              <div
                key={item.name}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  padding: '12px 16px',
                  borderRadius: '10px',
                  backgroundColor: 'var(--bg-tertiary)',
                  border: item.enabled ? `1px solid ${meta.color}66` : '1px solid var(--border)',
                  gap: '12px',
                  flexWrap: 'wrap',
                }}
              >
                <div style={{ minWidth: '200px', flex: 1 }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                    <span className="mono" style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                      {item.file_name}
                    </span>
                    <span
                      className="mono"
                      style={{
                        fontSize: '11px',
                        padding: '1px 7px',
                        borderRadius: '4px',
                        backgroundColor: 'rgba(148, 163, 184, 0.14)',
                        color: meta.color,
                        fontWeight: 600,
                      }}
                    >
                      lua_{item.component_type}@*custom.{item.name}
                    </span>
                    <span style={{ fontSize: '11px', color: 'var(--text-dim)' }}>{item.size_kb} KB</span>
                  </div>
                  <div style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
                    {item.description || '自定义 Rime Lua 脚本'}
                  </div>
                </div>

                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexShrink: 0 }}>
                  <select
                    value={item.component_type}
                    onChange={(e) => handleTypeChange(item.name, e.target.value)}
                    style={{
                      padding: '5px 8px',
                      borderRadius: '6px',
                      backgroundColor: 'var(--bg-secondary)',
                      border: '1px solid var(--border)',
                      color: 'var(--text-main)',
                      fontSize: '12px',
                      cursor: 'pointer',
                    }}
                    title="选择脚本挂载到的 Rime 引擎阶段"
                  >
                    <option value="translator">translator (翻译器)</option>
                    <option value="filter">filter (滤镜)</option>
                    <option value="processor">processor (处理器)</option>
                    <option value="segmentor">segmentor (切分器)</option>
                  </select>

                  <button
                    type="button"
                    onClick={() => openEditScript(item)}
                    title="在 WeaselTune 内编辑脚本"
                    style={{
                      display: 'inline-flex',
                      alignItems: 'center',
                      gap: '4px',
                      padding: '5px 9px',
                      borderRadius: '6px',
                      backgroundColor: 'var(--bg-secondary)',
                      border: '1px solid var(--border)',
                      color: 'var(--accent)',
                      fontSize: '12px',
                      cursor: 'pointer',
                    }}
                  >
                    <Edit3 size={13} /> 编辑
                  </button>

                  <button
                    type="button"
                    onClick={() => invoke('open_file_in_editor', { path: item.full_path })}
                    title="使用系统外部编辑器打开"
                    style={{
                      display: 'inline-flex',
                      alignItems: 'center',
                      padding: '5px 8px',
                      borderRadius: '6px',
                      backgroundColor: 'var(--bg-secondary)',
                      border: '1px solid var(--border)',
                      color: 'var(--text-muted)',
                      cursor: 'pointer',
                    }}
                  >
                    <ExternalLink size={13} />
                  </button>

                  <label className="toggle-switch" title={item.enabled ? '停用挂载' : '启用挂载'}>
                    <input
                      type="checkbox"
                      checked={item.enabled}
                      onChange={(e) => handleToggle(item.name, e.target.checked)}
                    />
                    <span className="slider"></span>
                  </label>

                  <button
                    type="button"
                    onClick={() => handleDelete(item)}
                    title="删除脚本"
                    style={{
                      display: 'inline-flex',
                      alignItems: 'center',
                      padding: '5px 8px',
                      borderRadius: '6px',
                      background: 'none',
                      border: '1px solid rgba(239, 68, 68, 0.3)',
                      color: '#f87171',
                      cursor: 'pointer',
                    }}
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {/* 内置 Lua 编辑器弹窗 */}
      {modalOpen && (
        <div
          style={{
            position: 'fixed',
            inset: 0,
            backgroundColor: 'rgba(0, 0, 0, 0.65)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            zIndex: 1200,
            padding: '20px',
          }}
        >
          <div
            className="glass-panel"
            style={{
              width: '100%',
              maxWidth: '720px',
              padding: '24px',
              borderRadius: '16px',
              backgroundColor: 'var(--bg-secondary)',
              border: '1px solid var(--border)',
              display: 'flex',
              flexDirection: 'column',
              gap: '14px',
              maxHeight: '88vh',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
              <div style={{ fontSize: '16px', fontWeight: 700, color: 'var(--text-main)' }}>
                {editingExisting ? `编辑自定义 Lua 脚本：${scriptName}.lua` : '新建自定义 Lua 脚本'}
              </div>
              <button
                type="button"
                onClick={() => setModalOpen(false)}
                style={{ background: 'none', border: 'none', color: 'var(--text-muted)', cursor: 'pointer' }}
              >
                <X size={18} />
              </button>
            </div>

            {!editingExisting && (
              <div style={{ display: 'flex', gap: '6px', flexWrap: 'wrap', alignItems: 'center' }}>
                <span style={{ fontSize: '12px', color: 'var(--text-dim)' }}>快速套用模板：</span>
                <button
                  type="button"
                  onClick={() => openNewWithTemplate('jt_zt_date')}
                  style={{ fontSize: '11px', padding: '3px 8px', borderRadius: '5px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', color: 'var(--text-main)', cursor: 'pointer' }}
                >
                  jt/zt 日期
                </button>
                <button
                  type="button"
                  onClick={() => openNewWithTemplate('blank_translator')}
                  style={{ fontSize: '11px', padding: '3px 8px', borderRadius: '5px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', color: 'var(--text-main)', cursor: 'pointer' }}
                >
                  空白 Translator
                </button>
                <button
                  type="button"
                  onClick={() => openNewWithTemplate('blank_filter')}
                  style={{ fontSize: '11px', padding: '3px 8px', borderRadius: '5px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', color: 'var(--text-main)', cursor: 'pointer' }}
                >
                  空白 Filter
                </button>
              </div>
            )}

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 180px', gap: '10px' }}>
              <div>
                <label style={{ display: 'block', fontSize: '11px', color: 'var(--text-dim)', marginBottom: '4px', fontWeight: 600 }}>
                  脚本名称（英文/数字/下划线，保存为 lua/custom/&lt;名称&gt;.lua）
                </label>
                <input
                  type="text"
                  disabled={editingExisting}
                  value={scriptName}
                  onChange={(e) => setScriptName(e.target.value)}
                  placeholder="例如 jt_zt_date"
                  className="mono"
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: '7px',
                    border: '1px solid var(--border)',
                    backgroundColor: editingExisting ? 'var(--bg-tertiary)' : 'var(--bg-primary)',
                    color: 'var(--text-main)',
                    fontSize: '13px',
                  }}
                />
              </div>
              <div>
                <label style={{ display: 'block', fontSize: '11px', color: 'var(--text-dim)', marginBottom: '4px', fontWeight: 600 }}>
                  挂载类型
                </label>
                <select
                  value={componentType}
                  onChange={(e) => setComponentType(e.target.value)}
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: '7px',
                    border: '1px solid var(--border)',
                    backgroundColor: 'var(--bg-primary)',
                    color: 'var(--text-main)',
                    fontSize: '13px',
                  }}
                >
                  <option value="translator">translator (翻译器)</option>
                  <option value="filter">filter (滤镜)</option>
                  <option value="processor">processor (处理器)</option>
                  <option value="segmentor">segmentor (切分器)</option>
                </select>
              </div>
            </div>

            <div>
              <label style={{ display: 'block', fontSize: '11px', color: 'var(--text-dim)', marginBottom: '4px', fontWeight: 600 }}>
                功能说明（可选）
              </label>
              <input
                type="text"
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="例如：输入 jt 出今天日期，zt 出昨天日期"
                style={{
                  width: '100%',
                  padding: '8px 10px',
                  borderRadius: '7px',
                  border: '1px solid var(--border)',
                  backgroundColor: 'var(--bg-primary)',
                  color: 'var(--text-main)',
                  fontSize: '13px',
                }}
              />
            </div>

            <div style={{ flex: 1, minHeight: '240px', display: 'flex', flexDirection: 'column' }}>
              <label style={{ display: 'block', fontSize: '11px', color: 'var(--text-dim)', marginBottom: '4px', fontWeight: 600 }}>
                Lua 脚本代码（需 <code className="mono">return</code> 对应函数）
              </label>
              <textarea
                value={content}
                onChange={(e) => {
                  setContent(e.target.value);
                  if (validationResult) setValidationResult(null);
                }}
                spellCheck={false}
                className="mono"
                style={{
                  flex: 1,
                  minHeight: '240px',
                  width: '100%',
                  padding: '12px',
                  borderRadius: '8px',
                  border: validationResult
                    ? validationResult.valid
                      ? '1px solid rgba(52, 211, 153, 0.6)'
                      : '1px solid rgba(239, 68, 68, 0.7)'
                    : '1px solid var(--border)',
                  backgroundColor: 'var(--bg-primary)',
                  color: 'var(--text-main)',
                  fontSize: '12.5px',
                  lineHeight: 1.55,
                  resize: 'vertical',
                }}
              />
            </div>

            {validationResult && (
              <div
                style={{
                  padding: '10px 12px',
                  borderRadius: '8px',
                  fontSize: '12px',
                  lineHeight: 1.55,
                  backgroundColor: validationResult.valid
                    ? validationResult.warnings.length > 0
                      ? 'rgba(245, 158, 11, 0.12)'
                      : 'rgba(52, 211, 153, 0.12)'
                    : 'rgba(239, 68, 68, 0.14)',
                  border: validationResult.valid
                    ? validationResult.warnings.length > 0
                      ? '1px solid rgba(245, 158, 11, 0.4)'
                      : '1px solid rgba(52, 211, 153, 0.4)'
                    : '1px solid rgba(239, 68, 68, 0.45)',
                  color: validationResult.valid
                    ? validationResult.warnings.length > 0
                      ? '#fbbf24'
                      : '#34d399'
                    : '#f87171',
                  maxHeight: '120px',
                  overflowY: 'auto',
                }}
              >
                {!validationResult.valid ? (
                  <>
                    <div style={{ fontWeight: 700, marginBottom: '4px' }}>
                      ❌ 语法校验未通过，已禁止保存与挂载：
                    </div>
                    {validationResult.errors.map((e, i) => (
                      <div key={i}>• {e}</div>
                    ))}
                  </>
                ) : (
                  <>
                    <div style={{ fontWeight: 700 }}>
                      {validationResult.warnings.length > 0
                        ? '⚠️ 语法检查通过（有以下建议）：'
                        : '✅ 语法与 Rime 组件规范校验通过！'}
                    </div>
                    {validationResult.warnings.map((w, i) => (
                      <div key={i}>• {w}</div>
                    ))}
                  </>
                )}
              </div>
            )}

            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '10px' }}>
              <label style={{ display: 'inline-flex', alignItems: 'center', gap: '8px', fontSize: '13px', color: 'var(--text-main)', cursor: 'pointer' }}>
                <input
                  type="checkbox"
                  checked={enabled}
                  onChange={(e) => setEnabled(e.target.checked)}
                />
                保存后默认启用挂载
              </label>
              <div style={{ display: 'flex', gap: '8px' }}>
                <button
                  type="button"
                  disabled={checkingSyntax}
                  onClick={() => runSyntaxCheck()}
                  style={{
                    padding: '8px 14px',
                    borderRadius: '7px',
                    border: '1px solid rgba(56, 189, 248, 0.45)',
                    backgroundColor: 'rgba(56, 189, 248, 0.12)',
                    color: '#38bdf8',
                    fontSize: '13px',
                    fontWeight: 600,
                    cursor: checkingSyntax ? 'not-allowed' : 'pointer',
                  }}
                >
                  {checkingSyntax ? '校验中...' : '检查语法'}
                </button>
                <button
                  type="button"
                  onClick={() => setModalOpen(false)}
                  style={{
                    padding: '8px 14px',
                    borderRadius: '7px',
                    border: '1px solid var(--border)',
                    backgroundColor: 'transparent',
                    color: 'var(--text-muted)',
                    fontSize: '13px',
                    cursor: 'pointer',
                  }}
                >
                  取消
                </button>
                <button
                  type="button"
                  disabled={saving || checkingSyntax}
                  onClick={handleSaveModal}
                  style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    gap: '6px',
                    padding: '8px 16px',
                    borderRadius: '7px',
                    border: 'none',
                    backgroundColor: '#0284c7',
                    color: '#fff',
                    fontSize: '13px',
                    fontWeight: 600,
                    cursor: saving ? 'not-allowed' : 'pointer',
                  }}
                >
                  <Save size={14} />
                  {saving ? '保存中...' : '校验并保存'}
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
