import React from 'react';
import { ColorSchemeItem, WeaselStyleConfig, RimeIceToggles } from '../types';

interface CandidatePreviewProps {
  styleConfig: WeaselStyleConfig;
  activeScheme?: ColorSchemeItem;
  toggles?: RimeIceToggles;
  activeSchemaId?: string;
}

export const CandidatePreview: React.FC<CandidatePreviewProps> = ({
  styleConfig,
  activeScheme,
  toggles,
  activeSchemaId,
}) => {
  const currentScheme: ColorSchemeItem = activeScheme || {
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

  const candidates = [
    { num: 1, text: '雾凇', comment: showSpelling ? 'wù sōng' : (showDictComment ? 'rime; frost' : '') },
    { num: 2, text: '务必', comment: showSpelling ? 'wù bì' : (showDictComment ? 'must; surely' : '') },
    { num: 3, text: '武汉', comment: showSpelling ? 'wǔ hàn' : (showDictComment ? 'Wuhan' : '') },
    { num: 4, text: '物理', comment: showSpelling ? 'wù lǐ' : (showDictComment ? 'physics' : '') },
    { num: 5, text: '舞台', comment: showSpelling ? 'wǔ tái' : (showDictComment ? 'stage' : '') },
    { num: 6, text: '武装', comment: showSpelling ? 'wǔ zhuāng' : (showDictComment ? 'arms; armed' : '') },
    { num: 7, text: '无线', comment: showSpelling ? 'wú xiàn' : (showDictComment ? 'wireless' : '') },
    { num: 8, text: '无畏', comment: showSpelling ? 'wú wèi' : (showDictComment ? 'fearless' : '') },
    { num: 9, text: '无奈', comment: showSpelling ? 'wú nài' : (showDictComment ? 'helpless' : '') },
    { num: 10, text: '无聊', comment: showSpelling ? 'wú liáo' : (showDictComment ? 'boring' : '') },
  ].slice(0, styleConfig.page_size || 5);

  const borderWidth = styleConfig.border_width ?? 0;
  const cornerRadius = styleConfig.corner_radius ?? 8;
  const marginX = styleConfig.margin_x ?? 8;
  const marginY = styleConfig.margin_y ?? 8;
  const effectiveFontPoint = styleConfig.font_point ?? 14;
  const effectiveLabelPoint = styleConfig.label_font_point ?? Math.max(10, effectiveFontPoint - 1);
  const effectiveCommentPoint = styleConfig.comment_font_point ?? Math.max(10, effectiveFontPoint - 1);

  const containerStyle: React.CSSProperties = {
    backgroundColor: currentScheme.back_color,
    border: borderWidth > 0 ? `${borderWidth}px solid ${currentScheme.border_color}` : 'none',
    borderRadius: `${cornerRadius}px`,
    fontFamily: styleConfig.font_face || 'Segoe UI, Microsoft YaHei UI, sans-serif',
    boxShadow:
      styleConfig.shadow_radius !== undefined && styleConfig.shadow_radius > 0
        ? `0 ${styleConfig.shadow_radius * 2}px ${styleConfig.shadow_radius * 4}px rgba(0, 0, 0, 0.35)`
        : '0 4px 16px rgba(0, 0, 0, 0.14)',
    padding: `${marginY}px ${marginX}px`,
    display: 'inline-flex',
    flexDirection: 'column',
    gap: `${styleConfig.spacing ?? 10}px`,
    overflow: 'hidden',
    transition: 'all 0.2s cubic-bezier(0.16, 1, 0.3, 1)',
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '14px' }}>
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
        <div style={{ fontSize: '15px', fontWeight: 700, color: 'var(--text-main)', letterSpacing: '-0.2px' }}>
          实时候选框模拟器（所见即所得）
        </div>
        <div style={{ display: 'flex', gap: '8px', alignItems: 'center' }}>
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
            {styleConfig.horizontal ? '横排布局' : '竖排布局'} · {currentScheme.name}
          </span>
        </div>
      </div>

      <div
        style={{
          background: 'var(--preview-backdrop)',
          borderRadius: '14px',
          padding: '32px 24px',
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          border: '1px solid var(--border)',
          minHeight: '170px',
        }}
      >
        {/* 宿主软件编辑区仿真演示 */}
        <div
          style={{
            marginBottom: '16px',
            fontSize: '13px',
            color: 'var(--text-primary)',
            display: 'flex',
            alignItems: 'center',
            gap: '8px',
            backgroundColor: 'var(--preview-cursor-box)',
            padding: '8px 16px',
            borderRadius: '8px',
            border: '1px solid var(--border)',
            boxShadow: 'var(--card-shadow)',
          }}
        >
          <span style={{ fontSize: '11px', color: 'var(--text-dim)', fontWeight: 600 }}>文本编辑窗口光标:</span>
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

        {/* 小狼毫浮动候选框本体 */}
        <div style={containerStyle}>
          {/* 当关闭 inline_preedit 时：小狼毫将拼音直接放在候选框最顶端 */}
          {!styleConfig.inline_preedit && (
            <div
              style={{
                padding: '6px 12px',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'space-between',
                gap: '12px',
              }}
            >
              <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
                <span style={{ fontSize: `${effectiveLabelPoint}pt`, color: currentScheme.text_color, fontWeight: 500 }}>
                  wu
                </span>
                <span
                  className="mono"
                  style={{
                    color: currentScheme.hilited_text_color || currentScheme.text_color,
                    backgroundColor: currentScheme.hilited_back_color || 'transparent',
                    padding: '1px 6px',
                    borderRadius: '4px',
                    fontWeight: 500,
                    fontSize: `${effectiveFontPoint}pt`,
                  }}
                >
                  song
                </span>
              </div>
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

              const effectiveHilitedRadius =
                styleConfig.hilited_corner_radius !== undefined
                  ? styleConfig.hilited_corner_radius
                  : Math.max(0, cornerRadius - 2);

              return (
                <div
                  key={cand.num}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: '6px',
                    padding: '7px 12px',
                    borderRadius: `${effectiveHilitedRadius}px`,
                    backgroundColor: candBack,
                    color: candText,
                    cursor: 'pointer',
                    fontSize: `${effectiveFontPoint}pt`,
                    lineHeight: 1.3,
                    whiteSpace: 'nowrap',
                  }}
                >
                  {/* 高亮候选词标记条 (如 Win11 hilited_mark_color 侧边强调色条) */}
                  {isHilited && currentScheme.hilited_mark_color && (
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
                  )}

                  {/* 序号（对齐小狼毫默认 label_format: "%s"，不额外追加英文句点） */}
                  <span
                    style={{
                      fontFamily: styleConfig.label_font_face || styleConfig.font_face || 'inherit',
                      fontSize: `${effectiveLabelPoint}pt`,
                      color: candLabel,
                    }}
                  >
                    {cand.num}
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
  );
};
