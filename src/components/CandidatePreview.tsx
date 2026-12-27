import React, { useState } from 'react';
import { Sun, Moon, Pin, PinOff } from 'lucide-react';
import { ColorSchemeItem, WeaselStyleConfig, RimeIceToggles } from '../types';

interface CandidatePreviewProps {
  styleConfig: WeaselStyleConfig;
  activeScheme?: ColorSchemeItem;
  darkScheme?: ColorSchemeItem;
  toggles?: RimeIceToggles;
  activeSchemaId?: string;
  isPinned?: boolean;
  onTogglePin?: () => void;
}

export const CandidatePreview: React.FC<CandidatePreviewProps> = ({
  styleConfig,
  activeScheme,
  darkScheme,
  toggles,
  activeSchemaId,
  isPinned = false,
  onTogglePin,
}) => {
  const [previewEnv, setPreviewEnv] = useState<'light' | 'dark'>('light');
  const isDarkPreview = previewEnv === 'dark';

  const currentScheme: ColorSchemeItem =
    (isDarkPreview && darkScheme ? darkScheme : activeScheme) || {
    id: 'default',
    name: '默认皮肤',
    author: 'Rime',
    back_color: '#ECEFF4',
    text_color: '#2E3440',
    label_color: '#4C566A',
    candidate_text_color: '#2E3440',
    hilited_text_color: '#ECEFF4',
    hilited_back_color: '#88C0D0',
    border_color: '#D8DEE9',
    comment_text_color: '#D08770',
  };

  const schemaId = (activeSchemaId || 'rime_ice').toLowerCase();
  const isWanxiang = schemaId.includes('wanxiang');
  const isFrost = schemaId.includes('frost');
  const isMint = schemaId.includes('mint');

  const showSpelling = toggles !== undefined ? Boolean(toggles.spelling_hints) : false;
  const showDictComment = isWanxiang
    ? Boolean(toggles?.chinese_english)
    : isFrost
      ? !showSpelling && Boolean(toggles?.chinese_english)
      : isMint
        ? false
        : !showSpelling && Boolean(toggles?.dict_comment_chinese_to_english);
  const showJaComment =
    !isWanxiang &&
    !isFrost &&
    !isMint &&
    !showSpelling &&
    !showDictComment &&
    Boolean(toggles?.dict_comment_chinese_to_japanese);

  const candidates = [
    { num: 1, text: '雾凇', comment: showSpelling ? 'wù sōng' : showJaComment ? 'n. 霧氷|むひょう' : (showDictComment ? 'rime; frost' : '') },
    { num: 2, text: '务必', comment: showSpelling ? 'wù bì' : showJaComment ? 'adv. 必ず|かならず' : (showDictComment ? 'must; surely' : '') },
    { num: 3, text: '武汉', comment: showSpelling ? 'wǔ hàn' : showJaComment ? 'n. 武漢|ぶかん' : (showDictComment ? 'Wuhan' : '') },
    { num: 4, text: '物理', comment: showSpelling ? 'wù lǐ' : showJaComment ? 'n. 物理|ぶつり' : (showDictComment ? 'physics' : '') },
    { num: 5, text: '舞台', comment: showSpelling ? 'wǔ tái' : showJaComment ? 'n. 舞台|ぶたい' : (showDictComment ? 'stage' : '') },
    { num: 6, text: '武装', comment: showSpelling ? 'wǔ zhuāng' : showJaComment ? 'n. 武装|ぶそう' : (showDictComment ? 'arms; armed' : '') },
    { num: 7, text: '无线', comment: showSpelling ? 'wú xiàn' : showJaComment ? 'n. 無線|むせん' : (showDictComment ? 'wireless' : '') },
    { num: 8, text: '无畏', comment: showSpelling ? 'wú wèi' : showJaComment ? 'adj. 恐れを知らない' : (showDictComment ? 'fearless' : '') },
    { num: 9, text: '无奈', comment: showSpelling ? 'wú nài' : showJaComment ? 'adj. やむを得ない' : (showDictComment ? 'helpless' : '') },
    { num: 10, text: '无聊', comment: showSpelling ? 'wú liáo' : showJaComment ? 'adj. 退屈|たいくつ' : (showDictComment ? 'boring' : '') },
  ].slice(0, styleConfig.page_size || 5);

  const borderWidth = styleConfig.border_width ?? 0;
  const cornerRadius = styleConfig.corner_radius ?? 8;
  const marginX = styleConfig.margin_x ?? 8;
  const marginY = styleConfig.margin_y ?? 8;
  const effectiveFontPoint = styleConfig.font_point ?? 14;
  const effectiveLabelPoint = styleConfig.label_font_point ?? Math.max(10, effectiveFontPoint - 1);
  const effectiveCommentPoint = styleConfig.comment_font_point ?? Math.max(10, effectiveFontPoint - 1);
  const effectiveHilitedRadius =
    styleConfig.hilited_corner_radius !== undefined
      ? styleConfig.hilited_corner_radius
      : Math.max(0, cornerRadius - 2);

  const shadowRadius = styleConfig.shadow_radius ?? 0;
  const shadowOffsetX = styleConfig.shadow_offset_x ?? 0;
  const shadowOffsetY = styleConfig.shadow_offset_y ?? (shadowRadius > 0 ? shadowRadius : 4);
  const shadowColor = currentScheme.shadow_color || 'rgba(0, 0, 0, 0.35)';
  const labelFormat = styleConfig.label_format ?? '%s';
  const markText = styleConfig.mark_text;
  const hilitePadX = styleConfig.hilite_padding_x ?? 12;
  const hilitePadY = styleConfig.hilite_padding_y ?? 7;

  const containerStyle: React.CSSProperties = {
    backgroundColor: currentScheme.back_color,
    border: borderWidth > 0 ? `${borderWidth}px solid ${currentScheme.border_color}` : 'none',
    borderRadius: `${cornerRadius}px`,
    fontFamily: styleConfig.font_face || 'Segoe UI, Microsoft YaHei UI, sans-serif',
    boxShadow:
      shadowRadius > 0
        ? `${shadowOffsetX}px ${shadowOffsetY}px ${shadowRadius * 2}px ${shadowColor}`
        : '0 4px 16px rgba(0, 0, 0, 0.14)',
    padding: `${marginY}px ${marginX}px`,
    display: 'inline-flex',
    flexDirection: 'column',
    gap: `${styleConfig.spacing ?? 10}px`,
    flexShrink: 0,
    overflow: 'hidden',
    transition: 'all 0.2s cubic-bezier(0.16, 1, 0.3, 1)',
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '14px' }}>
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '10px' }}>
        <div style={{ fontSize: '15px', fontWeight: 700, color: 'var(--text-main)', letterSpacing: '-0.2px' }}>
          实时候选框模拟器（所见即所得）
        </div>
        <div style={{ display: 'flex', gap: '8px', alignItems: 'center', flexWrap: 'wrap' }}>
          {onTogglePin && (
            <button
              type="button"
              onClick={onTogglePin}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '5px',
                fontSize: '12px',
                padding: '3px 10px',
                borderRadius: '6px',
                cursor: 'pointer',
                fontWeight: 600,
                border: isPinned ? '1px solid rgba(56, 189, 248, 0.5)' : '1px solid var(--border)',
                backgroundColor: isPinned ? 'rgba(56, 189, 248, 0.16)' : 'var(--bg-tertiary)',
                color: isPinned ? '#38bdf8' : 'var(--text-main)',
                transition: 'all 0.15s ease',
              }}
              title={isPinned ? '点击取消置顶，模拟器将随页面滚动' : '点击置顶模拟器，向下调整颜色/字体/间距时始终可见'}
            >
              {isPinned ? <Pin size={13} /> : <PinOff size={13} />}
              <span>{isPinned ? '已置顶' : '置顶预览'}</span>
            </button>
          )}
          <button
            type="button"
            onClick={() => setPreviewEnv((m) => (m === 'light' ? 'dark' : 'light'))}
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '5px',
              fontSize: '12px',
              padding: '3px 10px',
              borderRadius: '6px',
              cursor: 'pointer',
              fontWeight: 600,
              border: isDarkPreview ? '1px solid rgba(167, 139, 250, 0.5)' : '1px solid var(--border)',
              backgroundColor: isDarkPreview ? 'rgba(139, 92, 246, 0.18)' : 'var(--bg-tertiary)',
              color: isDarkPreview ? '#c4b5fd' : 'var(--text-main)',
              transition: 'all 0.15s ease',
            }}
            title={
              isDarkPreview
                ? '点击切换回亮色系统环境与亮色皮肤 (color_scheme) 预览'
                : '点击模拟 Windows 暗色主题环境与暗色皮肤 (color_scheme_dark) 预览'
            }
          >
            {isDarkPreview ? <Moon size={13} /> : <Sun size={13} />}
            <span>{isDarkPreview ? '模拟暗色中' : '模拟暗色主题'}</span>
          </button>
          <span
            style={{
              fontSize: '12px',
              color: styleConfig.inline_preedit ? '#38bdf8' : '#fbbf24',
              background: 'var(--bg-tertiary)',
              padding: '3px 10px',
              borderRadius: '6px',
              border: '1px solid var(--border)',
              fontWeight: 600,
            }}
          >
            {styleConfig.inline_preedit ? '已开启行内预编辑' : '已关闭行内预编辑 (框内显示拼音)'}
          </span>
          <span
            style={{
              fontSize: '12px',
              color: 'var(--text-muted)',
              background: 'var(--bg-tertiary)',
              padding: '3px 10px',
              borderRadius: '6px',
              border: '1px solid var(--border)',
            }}
          >
            {styleConfig.horizontal ? '横排布局' : '竖排布局'} · {isDarkPreview ? '暗色皮肤' : '亮色皮肤'}: {currentScheme.name}
          </span>
        </div>
      </div>

      <div
        style={{
          background: isDarkPreview
            ? 'radial-gradient(circle at 50% 0%, #1e293b 0%, #0f172a 75%)'
            : 'radial-gradient(circle at 50% 0%, #f8fafc 0%, #e2e8f0 100%)',
          borderRadius: '14px',
          padding: isPinned ? '18px 20px' : '32px 24px',
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          border: isDarkPreview ? '1px solid rgba(148, 163, 184, 0.25)' : '1px solid rgba(15, 23, 42, 0.12)',
          minHeight: isPinned ? 'auto' : '170px',
          overflow: 'hidden',
          transition: 'background 0.2s ease, border-color 0.2s ease, padding 0.2s ease',
        }}
      >
        {/* 宿主软件编辑区仿真演示 */}
        <div
          style={{
            marginBottom: isPinned ? '10px' : '16px',
            fontSize: '13px',
            color: isDarkPreview ? '#f1f5f9' : '#1e293b',
            display: 'flex',
            alignItems: 'center',
            gap: '8px',
            backgroundColor: isDarkPreview ? '#1e293b' : '#ffffff',
            padding: '8px 16px',
            borderRadius: '8px',
            border: isDarkPreview ? '1px solid rgba(148, 163, 184, 0.28)' : '1px solid rgba(15, 23, 42, 0.12)',
            boxShadow: isDarkPreview ? '0 4px 12px rgba(0, 0, 0, 0.35)' : '0 2px 8px rgba(15, 23, 42, 0.08)',
            transition: 'all 0.2s ease',
          }}
        >
          <span style={{ fontSize: '11px', color: isDarkPreview ? '#94a3b8' : '#64748b', fontWeight: 600 }}>文本编辑窗口光标:</span>
          <span>我在输入</span>
          {styleConfig.inline_preedit ? (
            <span
              style={{
                color: '#38bdf8',
                backgroundColor: 'rgba(56, 189, 248, 0.15)',
                padding: '1px 4px',
                borderRadius: '3px',
                borderBottom: '2px solid #38bdf8',
                fontWeight: 600,
              }}
              className="mono"
            >
              wusong
            </span>
          ) : null}
          <span
            style={{
              display: 'inline-block',
              width: '2px',
              height: '15px',
              backgroundColor: '#38bdf8',
              animation: 'spin 1s infinite',
            }}
          />
        </div>

        {/* 小狼毫浮动候选框本体（窄窗口横排溢出时居中安全滚动，不裁切首尾候选词） */}
        <div
          style={{
            width: '100%',
            overflowX: 'auto',
            overflowY: 'hidden',
            display: 'flex',
            justifyContent: 'safe center',
            paddingBottom: '8px',
          }}
        >
          <div style={containerStyle}>
          {/* 当关闭 inline_preedit 时：小狼毫将整段高亮拼音直接放在候选框最顶端 */}
          {!styleConfig.inline_preedit && (
            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '4px',
              }}
            >
              <span
                style={{
                  color: currentScheme.hilited_text_color || currentScheme.text_color,
                  backgroundColor: currentScheme.hilited_back_color || 'transparent',
                  padding: '4px 8px',
                  borderRadius: `${effectiveHilitedRadius}px`,
                  fontWeight: 400,
                  fontSize: `${effectiveFontPoint}pt`,
                  lineHeight: 1.3,
                  whiteSpace: 'nowrap',
                }}
              >
                wu song
              </span>
              <span
                style={{
                  fontSize: `${effectiveLabelPoint}pt`,
                  color: currentScheme.text_color,
                  lineHeight: 1,
                  userSelect: 'none',
                }}
              >
                ^
              </span>
            </div>
          )}

          {/* 候选词序列 */}
          <div
            style={{
              display: 'flex',
              flexDirection: styleConfig.horizontal ? 'row' : 'column',
              alignItems: styleConfig.horizontal ? 'center' : 'stretch',
              gap: `${styleConfig.candidate_spacing ?? (styleConfig.horizontal ? 12 : 6)}px`,
            }}
          >
            {candidates.map((cand, idx) => {
              const isHilited = idx === 0;
              const candBack = isHilited
                ? (currentScheme.hilited_candidate_back_color || currentScheme.hilited_back_color)
                : 'transparent';
              const candText = isHilited
                ? (currentScheme.hilited_candidate_text_color || currentScheme.hilited_text_color)
                : currentScheme.candidate_text_color;
              const candLabel = isHilited
                ? (currentScheme.hilited_candidate_text_color || currentScheme.hilited_text_color || currentScheme.label_color)
                : currentScheme.label_color;
              const candComment = isHilited
                ? (currentScheme.hilited_comment_text_color || currentScheme.candidate_text_color)
                : (currentScheme.comment_text_color || currentScheme.label_color || currentScheme.candidate_text_color);

              return (
                <div
                  key={cand.num}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: '6px',
                    padding: `${hilitePadY}px ${hilitePadX}px`,
                    borderRadius: `${effectiveHilitedRadius}px`,
                    backgroundColor: candBack,
                    color: candText,
                    cursor: 'pointer',
                    fontSize: `${effectiveFontPoint}pt`,
                    lineHeight: 1.3,
                    whiteSpace: 'nowrap',
                  }}
                >
                  {/* 高亮候选词标记（优先遵循 mark_text；空字符串表示不显示标记条） */}
                  {isHilited && markText !== '' && (
                    markText ? (
                      <span
                        style={{
                          color: currentScheme.hilited_mark_color || candText,
                          marginRight: '2px',
                          flexShrink: 0,
                          fontSize: `${effectiveLabelPoint}pt`,
                        }}
                      >
                        {markText}
                      </span>
                    ) : currentScheme.hilited_mark_color ? (
                      <span
                        style={{
                          display: 'inline-block',
                          width: '3px',
                          height: '14px',
                          borderRadius: '2px',
                          backgroundColor: currentScheme.hilited_mark_color,
                          marginRight: '2px',
                          flexShrink: 0,
                        }}
                      />
                    ) : null
                  )}

                  {/* 序号（遵循 label_format，默认 "%s"） */}
                  <span
                    style={{
                      fontFamily: styleConfig.label_font_face || styleConfig.font_face || 'inherit',
                      fontSize: `${effectiveLabelPoint}pt`,
                      color: candLabel,
                    }}
                  >
                    {labelFormat.includes('%s') ? labelFormat.replace('%s', String(cand.num)) : `${cand.num}${labelFormat}`}
                  </span>

                  {/* 候选字（小狼毫原生为常规字重，不对高亮项强行加粗） */}
                  <span
                    style={{
                      fontWeight: 400,
                    }}
                  >
                    {cand.text}
                  </span>

                  {/* 拼音注释 / 释义 */}
                  {cand.comment && (
                    <span
                      style={{
                        fontFamily: styleConfig.comment_font_face || styleConfig.font_face || 'inherit',
                        fontSize: `${effectiveCommentPoint}pt`,
                        color: candComment,
                        marginLeft: '4px',
                      }}
                    >
                      {cand.comment}
                    </span>
                  )}
                </div>
              );
            })}
          </div>
        </div>
        </div>
      </div>
    </div>
  );
};
