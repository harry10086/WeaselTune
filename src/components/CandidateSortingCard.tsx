import React, { useState } from 'react';
import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  Edit3,
  Languages,
  ListOrdered,
  Pin,
  Plus,
  RotateCcw,
  Sparkles,
  Trash2,
  Zap,
} from 'lucide-react';
import { PinCandRule, RimeIceToggles } from '../types';

interface CandidateSortingCardProps {
  toggles: RimeIceToggles;
  isIce: boolean;
  isIceDoublePinyin: boolean;
  updateToggles: (partial: Partial<RimeIceToggles>) => void;
}

const DEFAULT_ICE_PIN_RULES: PinCandRule[] = [
  { code: 'd', candidates: '的' },
  { code: 'm', candidates: '吗 嘛' },
  { code: 'hm', candidates: '后面' },
];

function splitCandidates(raw: string): { items: string[]; useArrow: boolean } {
  const trimmed = raw.trim();
  if (!trimmed) return { items: [], useArrow: false };
  if (trimmed.includes(' > ')) {
    return {
      items: trimmed
        .split(' > ')
        .map((s) => s.trim())
        .filter(Boolean),
      useArrow: true,
    };
  }
  return {
    items: trimmed.split(/\s+/).filter(Boolean),
    useArrow: false,
  };
}

function joinCandidates(items: string[], useArrow: boolean): string {
  const clean = items.map((s) => s.trim()).filter(Boolean);
  const needsArrow = useArrow || clean.some((s) => /\s/.test(s));
  return clean.join(needsArrow ? ' > ' : ' ');
}

const smallIconBtnStyle = (disabled = false): React.CSSProperties => ({
  display: 'inline-flex',
  alignItems: 'center',
  justifyContent: 'center',
  width: '26px',
  height: '26px',
  borderRadius: '6px',
  border: '1px solid var(--border)',
  backgroundColor: 'var(--bg-elevated)',
  color: disabled ? 'var(--text-dim)' : 'var(--text-muted)',
  opacity: disabled ? 0.35 : 1,
  cursor: disabled ? 'not-allowed' : 'pointer',
  padding: 0,
  flexShrink: 0,
});

export const CandidateSortingCard: React.FC<CandidateSortingCardProps> = ({
  toggles,
  isIce,
  isIceDoublePinyin,
  updateToggles,
}) => {
  const enableUserDict = toggles.enable_user_dict ?? true;
  const enableLongWordFilter = toggles.enable_long_word_filter ?? true;
  const reduceEnglishMode = toggles.reduce_english_mode ?? 'custom';
  const pinRules = toggles.pin_cand_rules ?? [];

  const [newCode, setNewCode] = useState('');
  const [newCandidates, setNewCandidates] = useState('');
  const [editingIndex, setEditingIndex] = useState<number | null>(null);
  const [editCode, setEditCode] = useState('');
  const [editCandidates, setEditCandidates] = useState('');

  const setPinRules = (next: PinCandRule[]) => {
    updateToggles({ pin_cand_rules: next });
  };

  const handleAddRule = () => {
    const code = newCode.trim();
    const candidates = newCandidates.trim();
    if (!code || !candidates) return;

    const existingIdx = pinRules.findIndex((r) => r.code === code);
    if (existingIdx >= 0) {
      const updated = [...pinRules];
      updated[existingIdx] = { code, candidates };
      setPinRules(updated);
    } else {
      setPinRules([...pinRules, { code, candidates }]);
    }
    setNewCode('');
    setNewCandidates('');
  };

  const handleMoveRule = (index: number, delta: -1 | 1) => {
    const target = index + delta;
    if (target < 0 || target >= pinRules.length) return;
    const next = [...pinRules];
    [next[index], next[target]] = [next[target], next[index]];
    setPinRules(next);
  };

  const handleMoveWord = (ruleIndex: number, wordIndex: number, delta: -1 | 1) => {
    const rule = pinRules[ruleIndex];
    if (!rule) return;
    const { items, useArrow } = splitCandidates(rule.candidates);
    const target = wordIndex + delta;
    if (target < 0 || target >= items.length) return;
    const reordered = [...items];
    [reordered[wordIndex], reordered[target]] = [reordered[target], reordered[wordIndex]];
    const next = [...pinRules];
    next[ruleIndex] = {
      ...rule,
      candidates: joinCandidates(reordered, useArrow),
    };
    setPinRules(next);
  };

  const handleRemoveRule = (index: number) => {
    setPinRules(pinRules.filter((_, i) => i !== index));
    if (editingIndex === index) {
      setEditingIndex(null);
    }
  };

  const handleStartEdit = (index: number) => {
    const rule = pinRules[index];
    if (!rule) return;
    setEditingIndex(index);
    setEditCode(rule.code);
    setEditCandidates(rule.candidates);
  };

  const handleSaveEdit = (index: number) => {
    const code = editCode.trim();
    const candidates = editCandidates.trim();
    if (!code || !candidates) return;
    const next = [...pinRules];
    next[index] = { code, candidates };
    setPinRules(next);
    setEditingIndex(null);
  };

  const handleResetDefaultPins = () => {
    setPinRules(DEFAULT_ICE_PIN_RULES.map((r) => ({ ...r })));
    setEditingIndex(null);
  };

  return (
    <div
      className="glass-panel"
      style={{
        padding: '24px',
        borderRadius: '16px',
        display: 'flex',
        flexDirection: 'column',
        gap: '16px',
      }}
    >
      {/* 卡片标题栏 */}
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '8px' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
          <ListOrdered size={20} color="var(--accent)" />
          <div>
            <div style={{ fontSize: '17px', fontWeight: 700, color: 'var(--text-main)' }}>
              候选词排序与调频控制
            </div>
            <div style={{ fontSize: '12px', color: 'var(--text-dim)', marginTop: '2px' }}>
              控制动态自动调频、长词/英文排位策略与特定编码候选词固定置顶顺序（修改后点击右上角“保存并部署”生效）
            </div>
          </div>
        </div>
      </div>

      {/* 调频与排位开关网格 */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fit, minmax(300px, 1fr))',
          gap: '14px',
        }}
      >
        {/* 自动调频开关 */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: '12px',
            padding: '14px 16px',
            borderRadius: '10px',
            backgroundColor: 'var(--bg-tertiary)',
            border: enableUserDict ? '1px solid var(--border-accent)' : '1px solid var(--border)',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
            <div
              style={{
                padding: '8px',
                borderRadius: '8px',
                backgroundColor: 'var(--accent-glow)',
                color: 'var(--accent)',
                flexShrink: 0,
              }}
            >
              <Zap size={18} />
            </div>
            <div>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                  动态自动调频
                </span>
                <span
                  style={{
                    fontSize: '11px',
                    fontWeight: 700,
                    padding: '2px 7px',
                    borderRadius: '4px',
                    backgroundColor: enableUserDict ? 'var(--accent-glow)' : 'rgba(239, 68, 68, 0.14)',
                    color: enableUserDict ? 'var(--accent)' : 'var(--accent-rose)',
                  }}
                >
                  {enableUserDict ? '已开启' : '已固定词序'}
                </span>
              </div>
              <div style={{ fontSize: '12px', color: 'var(--text-dim)', lineHeight: 1.5 }}>
                {enableUserDict
                  ? '随输入习惯动态提前常用词（translator/enable_user_dict）'
                  : '关闭动态调频，候选始终按词典和置顶规则固定顺序排列'}
              </div>
            </div>
          </div>
          <label className="toggle-switch" style={{ flexShrink: 0 }}>
            <input
              type="checkbox"
              checked={enableUserDict}
              onChange={(e) => updateToggles({ enable_user_dict: e.target.checked })}
            />
            <span className="slider"></span>
          </label>
        </div>

        {/* 长词优先开关 */}
        {isIce && (
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              gap: '12px',
              padding: '14px 16px',
              borderRadius: '10px',
              backgroundColor: 'var(--bg-tertiary)',
              border:
                !isIceDoublePinyin && enableLongWordFilter
                  ? '1px solid rgba(52, 211, 153, 0.45)'
                  : '1px solid var(--border)',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <div
                style={{
                  padding: '8px',
                  borderRadius: '8px',
                  backgroundColor: 'rgba(52, 211, 153, 0.14)',
                  color: 'var(--accent-green)',
                  flexShrink: 0,
                }}
              >
                <Sparkles size={18} />
              </div>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                    长词优先排位
                  </span>
                  <span
                    className="mono"
                    style={{
                      fontSize: '11px',
                      fontWeight: 600,
                      padding: '2px 7px',
                      borderRadius: '4px',
                      backgroundColor: 'var(--bg-elevated)',
                      color: 'var(--text-muted)',
                      border: '1px solid var(--border)',
                    }}
                  >
                    long_word_filter
                  </span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)', lineHeight: 1.5 }}>
                  {isIceDoublePinyin
                    ? '当前为双拼方案，雾凇双拼默认未挂载该滤镜，此开关仅对雾凇全拼生效'
                    : enableLongWordFilter
                      ? '将多字长词提前至第 4 位起展示（最多 2 个），适合整句长词连打'
                      : '已关闭长词提前，按原词典频率与用户词频自然展示'}
                </div>
              </div>
            </div>
            {!isIceDoublePinyin && (
              <label className="toggle-switch" style={{ flexShrink: 0 }}>
                <input
                  type="checkbox"
                  checked={enableLongWordFilter}
                  onChange={(e) => updateToggles({ enable_long_word_filter: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            )}
          </div>
        )}
      </div>

      {/* 降低英文候选排位 */}
      {isIce && (
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '12px',
            padding: '14px 16px',
            borderRadius: '10px',
            backgroundColor: 'var(--bg-tertiary)',
            border: '1px solid var(--border)',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
            <div
              style={{
                padding: '8px',
                borderRadius: '8px',
                backgroundColor: 'rgba(192, 132, 252, 0.14)',
                color: 'var(--accent-purple)',
                flexShrink: 0,
              }}
            >
              <Languages size={18} />
            </div>
            <div>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                  降低英文候选排位
                </span>
                <span
                  className="mono"
                  style={{
                    fontSize: '11px',
                    fontWeight: 600,
                    padding: '2px 7px',
                    borderRadius: '4px',
                    backgroundColor: 'var(--bg-elevated)',
                    color: 'var(--text-muted)',
                    border: '1px solid var(--border)',
                  }}
                >
                  reduce_english_filter
                </span>
              </div>
              <div style={{ fontSize: '12px', color: 'var(--text-dim)', marginTop: '3px' }}>
                避免中文输入时被短英文词抢占前列（如 she / he / we / you 等撞码词）
              </div>
            </div>
          </div>

          <div
            style={{
              display: 'inline-flex',
              padding: '3px',
              borderRadius: '8px',
              backgroundColor: 'var(--bg-secondary)',
              border: '1px solid var(--border)',
              gap: '4px',
            }}
          >
            {(
              [
                { id: 'custom', label: '智能降权 (默认)' },
                { id: 'all', label: '全部降权' },
                { id: 'none', label: '关闭降权' },
              ] as const
            ).map((opt) => {
              const active = reduceEnglishMode === opt.id;
              return (
                <button
                  key={opt.id}
                  type="button"
                  onClick={() => updateToggles({ reduce_english_mode: opt.id })}
                  style={{
                    padding: '5px 11px',
                    borderRadius: '6px',
                    border: active ? '1px solid var(--border-accent)' : '1px solid transparent',
                    fontSize: '12px',
                    fontWeight: active ? 700 : 500,
                    cursor: 'pointer',
                    backgroundColor: active ? 'var(--accent-glow)' : 'transparent',
                    color: active ? 'var(--accent)' : 'var(--text-dim)',
                  }}
                >
                  {opt.label}
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* 特定编码置顶 / 排序管理面板 */}
      {isIce && (
        <div
          style={{
            padding: '16px',
            borderRadius: '12px',
            backgroundColor: 'var(--bg-tertiary)',
            border: '1px solid var(--border)',
            display: 'flex',
            flexDirection: 'column',
            gap: '12px',
          }}
        >
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              flexWrap: 'wrap',
              gap: '10px',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
              <Pin size={16} color="var(--accent)" />
              <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                特定编码置顶 / 排序管理面板
              </span>
              <span
                style={{
                  fontSize: '11px',
                  fontWeight: 700,
                  padding: '2px 8px',
                  borderRadius: '10px',
                  backgroundColor: 'var(--accent-glow)',
                  color: 'var(--accent)',
                }}
              >
                {pinRules.length} 条规则
              </span>
            </div>
            <button
              type="button"
              onClick={handleResetDefaultPins}
              title="恢复雾凇内置置顶规则 (d→的, m→吗 嘛, hm→后面)"
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                padding: '5px 11px',
                borderRadius: '7px',
                border: '1px solid var(--border)',
                backgroundColor: 'var(--bg-elevated)',
                color: 'var(--text-muted)',
                fontSize: '12px',
                fontWeight: 600,
                cursor: 'pointer',
              }}
            >
              <RotateCcw size={13} />
              恢复雾凇默认
            </button>
          </div>

          <p style={{ fontSize: '12px', color: 'var(--text-dim)', lineHeight: 1.55 }}>
            为特定拼音编码强制锁定候选词靠前顺序（例如{' '}
            <code
              className="mono"
              style={{
                padding: '1px 5px',
                borderRadius: '4px',
                backgroundColor: 'var(--bg-elevated)',
                color: 'var(--accent)',
              }}
            >
              hm
            </code>{' '}
            →{' '}
            <code
              className="mono"
              style={{
                padding: '1px 5px',
                borderRadius: '4px',
                backgroundColor: 'var(--bg-elevated)',
                color: 'var(--text-primary)',
              }}
            >
              后面 号码
            </code>
            ，含空格词组可用{' '}
            <code
              className="mono"
              style={{
                padding: '1px 5px',
                borderRadius: '4px',
                backgroundColor: 'var(--bg-elevated)',
                color: 'var(--text-primary)',
              }}
            >
              &gt;
            </code>{' '}
            分隔）。支持直接点击词条左右箭头一键调换候选优先级。
          </p>

          {/* 新增规则行 */}
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
            <input
              type="text"
              className="mono"
              value={newCode}
              onChange={(e) => setNewCode(e.target.value)}
              placeholder="编码，如 hm 或 ni hao"
              style={{
                width: '170px',
                padding: '8px 12px',
                borderRadius: '8px',
                fontSize: '13px',
                outline: 'none',
              }}
            />
            <input
              type="text"
              value={newCandidates}
              onChange={(e) => setNewCandidates(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  handleAddRule();
                }
              }}
              placeholder="置顶候选词，按优先顺序空格分隔（如: 后面 号码）"
              style={{
                flex: '1 1 260px',
                padding: '8px 12px',
                borderRadius: '8px',
                fontSize: '13px',
                outline: 'none',
              }}
            />
            <button
              type="button"
              onClick={handleAddRule}
              disabled={!newCode.trim() || !newCandidates.trim()}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                padding: '8px 14px',
                borderRadius: '8px',
                backgroundColor: 'var(--accent-glow)',
                border: '1px solid var(--border-accent)',
                color: 'var(--accent)',
                fontSize: '13px',
                fontWeight: 600,
                cursor: !newCode.trim() || !newCandidates.trim() ? 'not-allowed' : 'pointer',
                opacity: !newCode.trim() || !newCandidates.trim() ? 0.45 : 1,
              }}
            >
              <Plus size={15} />
              添加规则
            </button>
          </div>

          {/* 规则列表 */}
          {pinRules.length === 0 ? (
            <div
              style={{
                padding: '16px',
                borderRadius: '10px',
                border: '1px dashed var(--border)',
                backgroundColor: 'var(--bg-card)',
                textAlign: 'center',
                fontSize: '12px',
                color: 'var(--text-dim)',
              }}
            >
              当前置顶规则为空（保存后将写入 <code className="mono">pin_cand_filter: []</code>
              ，覆盖方案内置默认置顶）
            </div>
          ) : (
            <div
              style={{
                display: 'flex',
                flexDirection: 'column',
                gap: '8px',
                maxHeight: '360px',
                overflowY: 'auto',
                paddingRight: '4px',
              }}
            >
              {pinRules.map((rule, idx) => {
                const isEditing = editingIndex === idx;
                const { items } = splitCandidates(rule.candidates);
                return (
                  <div
                    key={`${rule.code}-${idx}`}
                    style={{
                      padding: '10px 14px',
                      borderRadius: '10px',
                      backgroundColor: 'var(--bg-card)',
                      border: '1px solid var(--border)',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: '8px',
                    }}
                  >
                    {isEditing ? (
                      <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                        <input
                          type="text"
                          className="mono"
                          value={editCode}
                          onChange={(e) => setEditCode(e.target.value)}
                          style={{
                            width: '140px',
                            padding: '6px 10px',
                            borderRadius: '6px',
                            fontSize: '12px',
                            borderColor: 'var(--accent)',
                          }}
                        />
                        <input
                          type="text"
                          value={editCandidates}
                          onChange={(e) => setEditCandidates(e.target.value)}
                          onKeyDown={(e) => {
                            if (e.key === 'Enter') {
                              e.preventDefault();
                              handleSaveEdit(idx);
                            }
                          }}
                          style={{
                            flex: '1 1 200px',
                            padding: '6px 10px',
                            borderRadius: '6px',
                            fontSize: '12px',
                            borderColor: 'var(--accent)',
                          }}
                        />
                        <button
                          type="button"
                          className="btn-primary"
                          onClick={() => handleSaveEdit(idx)}
                          style={{
                            padding: '6px 12px',
                            borderRadius: '6px',
                            fontSize: '12px',
                            cursor: 'pointer',
                          }}
                        >
                          确定
                        </button>
                        <button
                          type="button"
                          onClick={() => setEditingIndex(null)}
                          style={{
                            padding: '6px 12px',
                            borderRadius: '6px',
                            border: '1px solid var(--border)',
                            backgroundColor: 'var(--bg-elevated)',
                            color: 'var(--text-muted)',
                            fontSize: '12px',
                            cursor: 'pointer',
                          }}
                        >
                          取消
                        </button>
                      </div>
                    ) : (
                      <div
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'space-between',
                          gap: '12px',
                          flexWrap: 'wrap',
                        }}
                      >
                        <div
                          style={{
                            display: 'flex',
                            alignItems: 'center',
                            gap: '8px',
                            flexWrap: 'wrap',
                            flex: 1,
                            minWidth: 0,
                          }}
                        >
                          <span
                            className="mono"
                            style={{
                              padding: '3px 9px',
                              borderRadius: '6px',
                              backgroundColor: 'var(--accent-glow)',
                              color: 'var(--accent)',
                              fontSize: '12px',
                              fontWeight: 700,
                              border: '1px solid var(--border-accent)',
                              flexShrink: 0,
                            }}
                          >
                            {rule.code}
                          </span>
                          <span style={{ color: 'var(--text-dim)', fontSize: '12px' }}>→</span>

                          <div style={{ display: 'flex', alignItems: 'center', gap: '6px', flexWrap: 'wrap' }}>
                            {items.map((word, wIdx) => (
                              <span
                                key={`${word}-${wIdx}`}
                                style={{
                                  display: 'inline-flex',
                                  alignItems: 'center',
                                  gap: '5px',
                                  padding: '3px 8px',
                                  borderRadius: '6px',
                                  backgroundColor: 'var(--bg-elevated)',
                                  border: '1px solid var(--border)',
                                  fontSize: '12px',
                                  color: 'var(--text-primary)',
                                }}
                              >
                                <span
                                  className="mono"
                                  style={{ fontSize: '10px', color: 'var(--text-dim)' }}
                                >
                                  #{wIdx + 1}
                                </span>
                                <span style={{ fontWeight: 600 }}>{word}</span>
                                {items.length > 1 && (
                                  <span
                                    style={{
                                      display: 'inline-flex',
                                      alignItems: 'center',
                                      gap: '2px',
                                      marginLeft: '2px',
                                      paddingLeft: '5px',
                                      borderLeft: '1px solid var(--border)',
                                    }}
                                  >
                                    <button
                                      type="button"
                                      disabled={wIdx === 0}
                                      onClick={() => handleMoveWord(idx, wIdx, -1)}
                                      title="前移一位"
                                      style={{
                                        border: 'none',
                                        background: 'transparent',
                                        color: wIdx === 0 ? 'var(--text-dim)' : 'var(--accent)',
                                        opacity: wIdx === 0 ? 0.3 : 1,
                                        cursor: wIdx === 0 ? 'not-allowed' : 'pointer',
                                        display: 'inline-flex',
                                        padding: '1px',
                                      }}
                                    >
                                      <ArrowLeft size={12} />
                                    </button>
                                    <button
                                      type="button"
                                      disabled={wIdx === items.length - 1}
                                      onClick={() => handleMoveWord(idx, wIdx, 1)}
                                      title="后移一位"
                                      style={{
                                        border: 'none',
                                        background: 'transparent',
                                        color:
                                          wIdx === items.length - 1
                                            ? 'var(--text-dim)'
                                            : 'var(--accent)',
                                        opacity: wIdx === items.length - 1 ? 0.3 : 1,
                                        cursor:
                                          wIdx === items.length - 1 ? 'not-allowed' : 'pointer',
                                        display: 'inline-flex',
                                        padding: '1px',
                                      }}
                                    >
                                      <ArrowRight size={12} />
                                    </button>
                                  </span>
                                )}
                              </span>
                            ))}
                          </div>
                        </div>

                        <div style={{ display: 'flex', alignItems: 'center', gap: '4px', flexShrink: 0 }}>
                          <button
                            type="button"
                            disabled={idx === 0}
                            onClick={() => handleMoveRule(idx, -1)}
                            title="规则上移"
                            style={smallIconBtnStyle(idx === 0)}
                          >
                            <ArrowUp size={13} />
                          </button>
                          <button
                            type="button"
                            disabled={idx === pinRules.length - 1}
                            onClick={() => handleMoveRule(idx, 1)}
                            title="规则下移"
                            style={smallIconBtnStyle(idx === pinRules.length - 1)}
                          >
                            <ArrowDown size={13} />
                          </button>
                          <button
                            type="button"
                            onClick={() => handleStartEdit(idx)}
                            title="编辑规则"
                            style={smallIconBtnStyle(false)}
                          >
                            <Edit3 size={13} />
                          </button>
                          <button
                            type="button"
                            onClick={() => handleRemoveRule(idx)}
                            title="删除规则"
                            style={{
                              ...smallIconBtnStyle(false),
                              color: 'var(--accent-rose)',
                            }}
                          >
                            <Trash2 size={13} />
                          </button>
                        </div>
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          )}
        </div>
      )}
    </div>
  );
};
