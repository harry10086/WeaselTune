import React, { useState } from 'react';
import { CustomPunctRule } from '../types';
import { Keyboard, Plus, Trash2, Sparkles } from 'lucide-react';

interface CustomPunctCardProps {
  rules: CustomPunctRule[];
  onChange: (rules: CustomPunctRule[]) => void;
}

const PUNCT_PRESETS: Array<{ label: string; desc: string; rules: CustomPunctRule[] }> = [
  {
    label: '+ 与 = 互换',
    desc: '按 = 直接输出 +，按 Shift+= 输出 =',
    rules: [
      { key: '=', half_shape: '+', full_shape: '', enabled: true },
      { key: '+', half_shape: '=', full_shape: '', enabled: true },
    ],
  },
  {
    label: '\\ → 顿号 、',
    desc: '半角反斜杠直接输出中文顿号',
    rules: [{ key: '\\', half_shape: '、', full_shape: '', enabled: true }],
  },
  {
    label: '. → 英文句点 .',
    desc: '方便输入代码、小数与域名',
    rules: [{ key: '.', half_shape: '.', full_shape: '', enabled: true }],
  },
];

export const CustomPunctCard: React.FC<CustomPunctCardProps> = ({ rules, onChange }) => {
  const [newKey, setNewKey] = useState('');
  const [newHalf, setNewHalf] = useState('');
  const [newFull, setNewFull] = useState('');
  const [notice, setNotice] = useState<string | null>(null);

  const flashNotice = (msg: string) => {
    setNotice(msg);
    setTimeout(() => setNotice(null), 3500);
  };

  const handleAddRule = () => {
    const k = newKey.trim();
    const h = newHalf.trim();
    const f = newFull.trim();
    if (!k) {
      flashNotice('请先输入触发按键（如 =、+、\\、;、/）');
      return;
    }
    if (!h && !f) {
      flashNotice('请至少填写「半角输出」或「全角输出」中的一项');
      return;
    }
    const next = [...rules];
    const existingIdx = next.findIndex((r) => r.key === k);
    const rule: CustomPunctRule = { key: k, half_shape: h, full_shape: f, enabled: true };
    if (existingIdx >= 0) {
      next[existingIdx] = rule;
      flashNotice(`已更新按键 "${k}" 的自定义标点映射`);
    } else {
      next.push(rule);
      flashNotice(`已添加按键 "${k}" 的自定义标点映射，点击右上角保存并部署生效`);
    }
    onChange(next);
    setNewKey('');
    setNewHalf('');
    setNewFull('');
  };

  const applyPreset = (presetRules: CustomPunctRule[], label: string) => {
    const next = [...rules];
    for (const pr of presetRules) {
      const idx = next.findIndex((r) => r.key === pr.key);
      if (idx >= 0) {
        next[idx] = { ...pr };
      } else {
        next.push({ ...pr });
      }
    }
    onChange(next);
    flashNotice(`已套用快捷预设「${label}」，点击右上角保存并部署生效`);
  };

  const handleUpdateRule = (idx: number, partial: Partial<CustomPunctRule>) => {
    const next = rules.map((r, i) => (i === idx ? { ...r, ...partial } : r));
    onChange(next);
  };

  const handleDeleteRule = (idx: number) => {
    onChange(rules.filter((_, i) => i !== idx));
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
          gap: '8px',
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
          <Keyboard size={20} color="#f59e0b" />
          <span>自定义标点映射 (punctuator patch)</span>
        </div>
        <span style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
          已启用{' '}
          <strong style={{ color: '#f59e0b' }}>{rules.filter((r) => r.enabled).length}</strong> 条 /
          共 {rules.length} 条
        </span>
      </div>

      <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '14px', lineHeight: 1.6 }}>
        采用 Rime 原生映射合并补丁（<code className="mono" style={{ color: '#38bdf8' }}>punctuator/half_shape/+</code> 与{' '}
        <code className="mono" style={{ color: '#38bdf8' }}>full_shape/+</code>）无损覆写指定标点按键，
        无需复制整份 <code className="mono">default.yaml</code>，自动同步至所有启用方案且部署永不丢失。
        支持 <code className="mono">=</code>、<code className="mono">+</code>、<code className="mono">/</code> 等全部符号键；多个候选请用竖线 <code className="mono">|</code> 分隔（例如 <code className="mono">……|…</code>）。
        <strong style={{ color: '#fbbf24' }}>仅在中文输入 + 中文标点模式下生效</strong>（英文输入模式或英文标点模式 <code className="mono">ascii_punct</code> 下均直接输出原始按键；若开启了 <code className="mono">- / =</code> 翻页，在弹出候选词时按 <code className="mono">=</code> 优先翻页，非选词状态下才触发此标点映射）。
      </p>

      {/* 快捷预设 */}
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: '8px',
          flexWrap: 'wrap',
          marginBottom: '16px',
        }}
      >
        <span style={{ fontSize: '12px', color: 'var(--text-dim)', display: 'inline-flex', alignItems: 'center', gap: '4px' }}>
          <Sparkles size={13} color="#f59e0b" /> 常用预设：
        </span>
        {PUNCT_PRESETS.map((p) => (
          <button
            key={p.label}
            type="button"
            onClick={() => applyPreset(p.rules, p.label)}
            title={p.desc}
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '4px',
              padding: '4px 10px',
              borderRadius: '6px',
              fontSize: '12px',
              fontWeight: 600,
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              color: 'var(--text-main)',
              cursor: 'pointer',
            }}
          >
            {p.label}
          </button>
        ))}
      </div>

      {notice && (
        <div
          style={{
            marginBottom: '14px',
            padding: '8px 12px',
            borderRadius: '8px',
            backgroundColor: 'rgba(245, 158, 11, 0.14)',
            border: '1px solid rgba(245, 158, 11, 0.4)',
            color: '#fbbf24',
            fontSize: '12px',
            fontWeight: 600,
          }}
        >
          {notice}
        </div>
      )}

      {/* 新增规则栏 */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: '110px 1fr 1fr auto',
          gap: '10px',
          alignItems: 'end',
          padding: '14px',
          borderRadius: '10px',
          backgroundColor: 'var(--bg-tertiary)',
          border: '1px solid var(--border)',
          marginBottom: '16px',
        }}
      >
        <div>
          <label style={{ display: 'block', fontSize: '11px', color: 'var(--text-dim)', marginBottom: '5px', fontWeight: 600 }}>
            触发按键
          </label>
          <input
            type="text"
            value={newKey}
            onChange={(e) => setNewKey(e.target.value)}
            placeholder="如 ="
            className="mono"
            style={{
              width: '100%',
              padding: '8px 10px',
              borderRadius: '7px',
              border: '1px solid var(--border)',
              backgroundColor: 'var(--bg-secondary)',
              color: 'var(--text-main)',
              fontSize: '13px',
            }}
          />
        </div>
        <div>
          <label style={{ display: 'block', fontSize: '11px', color: 'var(--text-dim)', marginBottom: '5px', fontWeight: 600 }}>
            半角输出 (half_shape)
          </label>
          <input
            type="text"
            value={newHalf}
            onChange={(e) => setNewHalf(e.target.value)}
            placeholder="如 + （多个候选可用 | 分隔）"
            style={{
              width: '100%',
              padding: '8px 10px',
              borderRadius: '7px',
              border: '1px solid var(--border)',
              backgroundColor: 'var(--bg-secondary)',
              color: 'var(--text-main)',
              fontSize: '13px',
            }}
          />
        </div>
        <div>
          <label style={{ display: 'block', fontSize: '11px', color: 'var(--text-dim)', marginBottom: '5px', fontWeight: 600 }}>
            全角输出 (full_shape，可选)
          </label>
          <input
            type="text"
            value={newFull}
            onChange={(e) => setNewFull(e.target.value)}
            placeholder="留空则保留方案默认"
            style={{
              width: '100%',
              padding: '8px 10px',
              borderRadius: '7px',
              border: '1px solid var(--border)',
              backgroundColor: 'var(--bg-secondary)',
              color: 'var(--text-main)',
              fontSize: '13px',
            }}
          />
        </div>
        <button
          type="button"
          onClick={handleAddRule}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '5px',
            padding: '8px 14px',
            borderRadius: '7px',
            backgroundColor: '#0284c7',
            color: '#fff',
            border: 'none',
            fontSize: '13px',
            fontWeight: 600,
            cursor: 'pointer',
            height: '36px',
            whiteSpace: 'nowrap',
          }}
        >
          <Plus size={14} /> 添加映射
        </button>
      </div>

      {/* 已配置规则列表 */}
      {rules.length === 0 ? (
        <div
          style={{
            padding: '18px',
            borderRadius: '10px',
            border: '1px dashed var(--border)',
            textAlign: 'center',
            fontSize: '12px',
            color: 'var(--text-dim)',
          }}
        >
          暂未添加自定义标点映射。可直接点击上方预设（如「+ 与 = 互换」）或手动添加。
        </div>
      ) : (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
          {rules.map((r, idx) => (
            <div
              key={`${r.key}-${idx}`}
              style={{
                display: 'grid',
                gridTemplateColumns: '72px 1fr 1fr auto auto',
                gap: '10px',
                alignItems: 'center',
                padding: '10px 14px',
                borderRadius: '9px',
                backgroundColor: 'var(--bg-tertiary)',
                border: r.enabled ? '1px solid rgba(245, 158, 11, 0.35)' : '1px solid var(--border)',
                opacity: r.enabled ? 1 : 0.65,
              }}
            >
              <span
                className="mono"
                style={{
                  textAlign: 'center',
                  padding: '4px 8px',
                  borderRadius: '6px',
                  backgroundColor: 'var(--bg-elevated)',
                  color: 'var(--accent)',
                  fontWeight: 700,
                  fontSize: '14px',
                  border: '1px solid var(--border)',
                }}
              >
                {r.key}
              </span>
              <input
                type="text"
                value={r.half_shape}
                onChange={(e) => handleUpdateRule(idx, { half_shape: e.target.value })}
                placeholder="半角输出（留空不覆写）"
                style={{
                  width: '100%',
                  padding: '6px 10px',
                  borderRadius: '6px',
                  border: '1px solid var(--border)',
                  backgroundColor: 'var(--bg-secondary)',
                  color: 'var(--text-main)',
                  fontSize: '13px',
                }}
              />
              <input
                type="text"
                value={r.full_shape}
                onChange={(e) => handleUpdateRule(idx, { full_shape: e.target.value })}
                placeholder="全角输出（留空不覆写）"
                style={{
                  width: '100%',
                  padding: '6px 10px',
                  borderRadius: '6px',
                  border: '1px solid var(--border)',
                  backgroundColor: 'var(--bg-secondary)',
                  color: 'var(--text-main)',
                  fontSize: '13px',
                }}
              />
              <label className="toggle-switch" title={r.enabled ? '停用此条映射' : '启用此条映射'}>
                <input
                  type="checkbox"
                  checked={r.enabled}
                  onChange={(e) => handleUpdateRule(idx, { enabled: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
              <button
                type="button"
                onClick={() => handleDeleteRule(idx)}
                title="删除此条映射"
                style={{
                  background: 'none',
                  border: '1px solid rgba(239, 68, 68, 0.3)',
                  color: '#f87171',
                  borderRadius: '6px',
                  padding: '5px 8px',
                  cursor: 'pointer',
                  display: 'flex',
                  alignItems: 'center',
                }}
              >
                <Trash2 size={14} />
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};
