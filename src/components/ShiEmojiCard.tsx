import React from 'react';
import { ShiEmojiConfig } from '../types';
import { SmilePlus, Download, Info, AlertTriangle } from 'lucide-react';

interface ShiEmojiCardProps {
  installed: boolean;
  config: ShiEmojiConfig;
  switcherHotkeys?: string[];
  onChange: (next: ShiEmojiConfig) => void;
  onNavigateToStore?: () => void;
}

const DEFAULT_CONFIG: ShiEmojiConfig = {
  enabled: false,
  default_state: 'remember',
  tier: 'general',
  zero_key: false,
  emoji_only: false,
  skin: 'default',
  gender: 'neutral',
  adult: true,
};

const DEFAULT_STATE_OPTIONS: Array<{
  value: NonNullable<ShiEmojiConfig['default_state']>;
  label: string;
  desc: string;
}> = [
  { value: 'on', label: '默认开启', desc: '每次部署/启动默认「诗Emoji开」（写入 reset: 1）' },
  { value: 'off', label: '默认关闭', desc: '每次部署/启动默认「诗Emoji关」（写入 reset: 0）' },
  { value: 'remember', label: '记忆上次', desc: '不写 reset，通过 save_options 记住上次切换状态' },
];

const TIER_OPTIONS: Array<{ value: ShiEmojiConfig['tier']; label: string; desc: string }> = [
  { value: 'strict', label: '严格 (strict)', desc: '最克制，仅命中核心精准语义与 1,906 枚基础 Emoji' },
  { value: 'general', label: '一般 (general · 默认)', desc: '平衡准确率与联想丰富度，日常推荐' },
  { value: 'divergent', label: '发散 (divergent)', desc: '更丰富的梗词/组合联想（如「牛逼」→🐂🍺）' },
];

const SKIN_OPTIONS: Array<{ value: ShiEmojiConfig['skin']; label: string }> = [
  { value: 'default', label: '原色（默认）' },
  { value: 'light', label: '浅' },
  { value: 'medium_light', label: '中浅' },
  { value: 'medium', label: '中' },
  { value: 'medium_dark', label: '中深' },
  { value: 'dark', label: '深' },
];

const GENDER_OPTIONS: Array<{ value: ShiEmojiConfig['gender']; label: string }> = [
  { value: 'neutral', label: '中性（默认）' },
  { value: 'female', label: '女性' },
  { value: 'male', label: '男性' },
];

function formatHotkeyLabel(hk: string): string {
  return hk
    .replace(/Control\+/gi, 'Ctrl+')
    .replace(/grave/gi, '`')
    .replace(/Shift\+/gi, 'Shift+')
    .replace(/Alt\+/gi, 'Alt+');
}

export const ShiEmojiCard: React.FC<ShiEmojiCardProps> = ({
  installed,
  config,
  switcherHotkeys,
  onChange,
  onNavigateToStore,
}) => {
  const cur: ShiEmojiConfig = {
    ...DEFAULT_CONFIG,
    ...config,
    default_state: config.default_state || 'remember',
  };
  const update = (patch: Partial<ShiEmojiConfig>) => onChange({ ...cur, ...patch });

  const hotkeys = switcherHotkeys || [];
  const hotkeyText =
    hotkeys.length > 0
      ? hotkeys.map(formatHotkeyLabel).join(' / ')
      : '';

  return (
    <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          marginBottom: '10px',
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
            flexWrap: 'wrap',
          }}
        >
          <SmilePlus size={20} color="var(--accent-amber)" />
          <span>诗Emoji · 智能候选表情联想</span>
          <span
            style={{
              fontSize: '11px',
              fontWeight: 600,
              padding: '2px 8px',
              borderRadius: '10px',
              backgroundColor: installed ? 'rgba(52, 211, 153, 0.14)' : 'var(--bg-elevated)',
              color: installed ? 'var(--accent-green)' : 'var(--text-dim)',
              border: installed ? '1px solid rgba(52, 211, 153, 0.35)' : '1px solid var(--border)',
            }}
          >
            {installed ? '插件已安装' : '未安装'}
          </span>
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
          {!installed && onNavigateToStore && (
            <button
              type="button"
              className="btn-primary"
              onClick={onNavigateToStore}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                padding: '6px 13px',
                borderRadius: '8px',
                fontSize: '12px',
                cursor: 'pointer',
              }}
            >
              <Download size={13} />
              前往方案下载与更新安装
            </button>
          )}
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <span style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
              {cur.enabled ? '已启用挂载' : '默认关闭'}
            </span>
            <label className="toggle-switch" title={installed ? '启用或停用诗Emoji插件挂载' : '请先安装插件后再启用'}>
              <input
                type="checkbox"
                checked={cur.enabled && installed}
                disabled={!installed}
                onChange={(e) => update({ enabled: e.target.checked })}
              />
              <span className="slider"></span>
            </label>
          </div>
        </div>
      </div>

      <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '14px', lineHeight: 1.6 }}>
        基于 <code className="mono" style={{ color: 'var(--accent)' }}>YebaiZhao/rime-shi-emoji</code>（MIT），
        仅在高亮候选旁预览 <code className="mono">〔诗Emoji 🧑‍💻〕</code>，不改变原候选顺序。
        部署后可通过<strong style={{ color: 'var(--text-main)' }}>方案选单切换快捷键</strong>
        {hotkeyText ? (
          <>
            （当前：<code className="mono" style={{ color: 'var(--accent)' }}>{hotkeyText}</code>）
          </>
        ) : (
          <span style={{ color: 'var(--accent-amber)' }}>（当前未设置，可在「输入行为与按键」中配置，或在下方设为「默认开启」）</span>
        )}
        切换「诗Emoji关 / 诗Emoji开」。
      </p>

      {!installed ? (
        <div
          style={{
            padding: '14px 16px',
            borderRadius: '10px',
            border: '1px dashed var(--border)',
            backgroundColor: 'var(--bg-tertiary)',
            fontSize: '12.5px',
            color: 'var(--text-dim)',
            display: 'flex',
            alignItems: 'center',
            gap: '8px',
          }}
        >
          <Info size={15} color="var(--accent)" style={{ flexShrink: 0 }} />
          <span>
            该插件为可选扩展，不会默认安装。如需测试，请点击右上角「前往方案下载与更新安装」下载 <code className="mono">rime-shi-emoji-runtime.zip</code>（约 3 MB），解压至 <code className="mono">lua/shi_emoji/</code> 后返回此处启用。
          </span>
        </div>
      ) : (
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            gap: '14px',
            opacity: cur.enabled ? 1 : 0.6,
          }}
        >
          {/* 默认开关状态 */}
          <div
            style={{
              padding: '12px 14px',
              borderRadius: '10px',
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              display: 'flex',
              flexDirection: 'column',
              gap: '8px',
            }}
          >
            <span style={{ fontSize: '12.5px', fontWeight: 700, color: 'var(--text-main)' }}>
              初始开关状态（部署/启动时默认开或关）
            </span>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(190px, 1fr))', gap: '8px' }}>
              {DEFAULT_STATE_OPTIONS.map((opt) => {
                const active = (cur.default_state || 'remember') === opt.value;
                return (
                  <button
                    key={opt.value}
                    type="button"
                    onClick={() => update({ default_state: opt.value })}
                    style={{
                      padding: '9px 11px',
                      borderRadius: '8px',
                      border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                      backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                      color: active ? 'var(--accent)' : 'var(--text-primary)',
                      textAlign: 'left',
                      cursor: 'pointer',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: '3px',
                    }}
                  >
                    <span style={{ fontSize: '12.5px', fontWeight: 700 }}>{opt.label}</span>
                    <span style={{ fontSize: '11px', color: 'var(--text-dim)', lineHeight: 1.4 }}>{opt.desc}</span>
                  </button>
                );
              })}
            </div>
          </div>

          {/* 联想档位 */}
          <div
            style={{
              padding: '12px 14px',
              borderRadius: '10px',
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              display: 'flex',
              flexDirection: 'column',
              gap: '8px',
            }}
          >
            <span style={{ fontSize: '12.5px', fontWeight: 700, color: 'var(--text-main)' }}>
              联想强度档位（<code className="mono" style={{ fontWeight: 500 }}>shi_emoji/tier</code>）
            </span>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(190px, 1fr))', gap: '8px' }}>
              {TIER_OPTIONS.map((opt) => {
                const active = cur.tier === opt.value;
                return (
                  <button
                    key={opt.value}
                    type="button"
                    onClick={() => update({ tier: opt.value })}
                    style={{
                      padding: '9px 11px',
                      borderRadius: '8px',
                      border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                      backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                      color: active ? 'var(--accent)' : 'var(--text-primary)',
                      textAlign: 'left',
                      cursor: 'pointer',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: '3px',
                    }}
                  >
                    <span style={{ fontSize: '12.5px', fontWeight: 700 }}>{opt.label}</span>
                    <span style={{ fontSize: '11px', color: 'var(--text-dim)', lineHeight: 1.4 }}>{opt.desc}</span>
                  </button>
                );
              })}
            </div>

            {/* 与发散档关联的子开关：发散到重口味 */}
            <div
              style={{
                marginTop: '2px',
                padding: '9px 12px',
                borderRadius: '8px',
                backgroundColor: 'var(--bg-card)',
                border: cur.tier === 'divergent' ? '1px solid var(--border-accent)' : '1px solid var(--border-light)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'space-between',
                gap: '10px',
                opacity: cur.tier === 'divergent' ? 1 : 0.55,
              }}
            >
              <div>
                <div style={{ fontSize: '12.5px', fontWeight: 700, color: 'var(--text-main)' }}>
                  发散到重口味
                  <span style={{ fontSize: '11px', fontWeight: 500, color: 'var(--text-dim)', marginLeft: '6px' }}>
                    （<code className="mono">shi_emoji/adult</code>）
                  </span>
                </div>
                <div style={{ fontSize: '11px', color: 'var(--text-dim)', marginTop: '2px' }}>
                  {cur.tier === 'divergent'
                    ? '开启后补充擦边、地狱梗等扩展联想（如「戴绿帽」「地狱笑话」「爆头」）'
                    : '仅在上方选择「发散 (divergent)」档位时生效'}
                </div>
              </div>
              <label
                className="toggle-switch"
                title={cur.tier === 'divergent' ? '启用或关闭发散档的重口味扩展联想' : '需先选择「发散 (divergent)」档位'}
              >
                <input
                  type="checkbox"
                  checked={cur.adult}
                  disabled={cur.tier !== 'divergent'}
                  onChange={(e) => update({ adult: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          </div>

          {/* 肤色与性别 */}
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(240px, 1fr))', gap: '12px' }}>
            <div
              style={{
                padding: '12px 14px',
                borderRadius: '10px',
                backgroundColor: 'var(--bg-tertiary)',
                border: '1px solid var(--border)',
                display: 'flex',
                flexDirection: 'column',
                gap: '8px',
              }}
            >
              <span style={{ fontSize: '12.5px', fontWeight: 700, color: 'var(--text-main)' }}>
                肤色偏好（<code className="mono" style={{ fontWeight: 500 }}>shi_emoji/skin</code>）
              </span>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px' }}>
                {SKIN_OPTIONS.map((opt) => {
                  const active = cur.skin === opt.value;
                  return (
                    <button
                      key={opt.value}
                      type="button"
                      onClick={() => update({ skin: opt.value })}
                      style={{
                        padding: '5px 10px',
                        borderRadius: '6px',
                        border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                        backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                        color: active ? 'var(--accent)' : 'var(--text-muted)',
                        fontSize: '12px',
                        fontWeight: active ? 700 : 500,
                        cursor: 'pointer',
                      }}
                    >
                      {opt.label}
                    </button>
                  );
                })}
              </div>
            </div>

            <div
              style={{
                padding: '12px 14px',
                borderRadius: '10px',
                backgroundColor: 'var(--bg-tertiary)',
                border: '1px solid var(--border)',
                display: 'flex',
                flexDirection: 'column',
                gap: '8px',
              }}
            >
              <span style={{ fontSize: '12.5px', fontWeight: 700, color: 'var(--text-main)' }}>
                性别偏好（<code className="mono" style={{ fontWeight: 500 }}>shi_emoji/gender</code>）
              </span>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px' }}>
                {GENDER_OPTIONS.map((opt) => {
                  const active = cur.gender === opt.value;
                  return (
                    <button
                      key={opt.value}
                      type="button"
                      onClick={() => update({ gender: opt.value })}
                      style={{
                        padding: '5px 10px',
                        borderRadius: '6px',
                        border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                        backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                        color: active ? 'var(--accent)' : 'var(--text-muted)',
                        fontSize: '12px',
                        fontWeight: active ? 700 : 500,
                        cursor: 'pointer',
                      }}
                    >
                      {opt.label}
                    </button>
                  );
                })}
              </div>
            </div>
          </div>

          {/* 主键区 0 键行为（三选一） */}
          <div
            style={{
              padding: '12px 14px',
              borderRadius: '10px',
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              display: 'flex',
              flexDirection: 'column',
              gap: '8px',
            }}
          >
            <span style={{ fontSize: '12.5px', fontWeight: 700, color: 'var(--text-main)' }}>
              主键区 <code className="mono" style={{ fontWeight: 600 }}>0</code> 键快捷上屏行为
              <span style={{ fontSize: '11px', fontWeight: 400, color: 'var(--text-dim)', marginLeft: '6px' }}>
                （实验选项，不含小键盘 NumPad 0）
              </span>
            </span>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(190px, 1fr))', gap: '8px' }}>
              {(
                [
                  {
                    key: 'off',
                    label: '关闭',
                    desc: '不接管 0 键，保持原输入法按键功能',
                    zero_key: false,
                    emoji_only: false,
                  },
                  {
                    key: 'text_and_emoji',
                    label: '原文 + Emoji',
                    desc: '例如选中「虾仁」按 0 → 上屏「虾仁 🍤」',
                    zero_key: true,
                    emoji_only: false,
                  },
                  {
                    key: 'emoji_only',
                    label: '仅 Emoji',
                    desc: '例如选中「虾仁」按 0 → 上屏「🍤」',
                    zero_key: true,
                    emoji_only: true,
                  },
                ] as const
              ).map((opt) => {
                const curMode = !cur.zero_key ? 'off' : cur.emoji_only ? 'emoji_only' : 'text_and_emoji';
                const active = curMode === opt.key;
                return (
                  <button
                    key={opt.key}
                    type="button"
                    onClick={() =>
                      update({
                        zero_key: opt.zero_key,
                        emoji_only: opt.zero_key ? opt.emoji_only : cur.emoji_only,
                      })
                    }
                    style={{
                      padding: '9px 11px',
                      borderRadius: '8px',
                      border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                      backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                      color: active ? 'var(--accent)' : 'var(--text-primary)',
                      textAlign: 'left',
                      cursor: 'pointer',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: '3px',
                    }}
                  >
                    <span style={{ fontSize: '12.5px', fontWeight: 700 }}>{opt.label}</span>
                    <span style={{ fontSize: '11px', color: 'var(--text-dim)', lineHeight: 1.4 }}>{opt.desc}</span>
                  </button>
                );
              })}
            </div>
          </div>

          {/* 说明与按键兼容性备注 */}
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
              fontSize: '12px',
              color: 'var(--text-muted)',
              padding: '9px 12px',
              borderRadius: '8px',
              backgroundColor: 'var(--bg-card)',
              border: '1px solid var(--border-light)',
              flexWrap: 'wrap',
            }}
          >
            <strong style={{ color: 'var(--text-main)' }}>副键兼容说明：</strong>
            <span style={{ color: 'var(--text-dim)' }}>
              <code className="mono">Alt+0</code> / <code className="mono">Alt+回车</code> 用于执行另一种上屏方式，仅在 macOS / 部分前端稳定可用（Windows 小狼毫可能被系统拦截，待上游适配）。
            </span>
          </div>

          {cur.zero_key && (
            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '6px',
                fontSize: '11.5px',
                color: 'var(--accent-amber)',
                padding: '8px 12px',
                borderRadius: '8px',
                backgroundColor: 'rgba(251, 191, 36, 0.1)',
                border: '1px solid rgba(251, 191, 36, 0.3)',
              }}
            >
              <AlertTriangle size={14} style={{ flexShrink: 0 }} />
              <span>已开启实验 0 键：仅识别主键区数字 0（keycode 0x30），不识别小键盘 NumPad 0；Alt+0 / Alt+回车 仅在 macOS / 部分前端稳定可用，待上游适配 Windows。如当前方案每页候选达到 10 个或绑定了 0 键功能，请确认不存在按键冲突。</span>
            </div>
          )}

          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: '6px',
              fontSize: '11.5px',
              color: 'var(--text-dim)',
              lineHeight: 1.5,
            }}
          >
            <Info size={13} color="var(--accent)" style={{ flexShrink: 0 }} />
            <span>
              说明：修改后请点击顶部「保存并重新部署」。如候选同时出现两个 Emoji，可关闭方案自带的 Emoji 开关避免重复。
            </span>
          </div>
        </div>
      )}
    </div>
  );
};
