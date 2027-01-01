/** Energy and card-kind symbols, drawn here: one 24-unit box each, in the current colour. */
import type { Card, EnergyType } from "../engine/types.ts";

const TYPE: Record<EnergyType, string> = {
  grass: "M4 20C3 9 10 3 21 3c0 12-5 18-14 16.5C8.500 14.500 11.500 11 15 8.500 10.500 10.500 6.500 14.500 4 20Z",
  fire: "M12.500 1.500c.8 4.500 6.500 7 6.500 13.200A7 7 0 0 1 12 22a7 7 0 0 1-7-7.200c0-3.300 1.900-5.300 3.300-7.300.3 1.800 1 2.800 2.200 3.400-.6-3.700.2-6.900 2-9.400Zm-.4 11.700c-1.600 1.700-2.600 2.900-2.600 4.500a2.600 2.600 0 0 0 5.200 0c0-1.700-1.400-2.700-2.600-4.500Z",
  water: "M12 1.500c3.700 5 7 8.700 7 13A7 7 0 0 1 5 14.500c0-4.300 3.300-8 7-13Zm-4 13a4 4 0 0 0 4 4v-2a2 2 0 0 1-2-2H8Z",
  lightning: "M14.500 1 4 13.500h6L8 23l12-14h-7l1.500-8Z",
  psychic: "M12 5c6 0 10.500 7 10.500 7S18 19 12 19 1.500 12 1.500 12 6 5 12 5Zm0 2.800a4.200 4.200 0 1 0 0 8.400 4.200 4.200 0 0 0 0-8.400Zm0 2.200a2 2 0 1 1 0 4 2 2 0 0 1 0-4Z",
  fighting: "M5 10V6.500a1.800 1.800 0 0 1 3.500 0V9h.4V4.800a1.800 1.800 0 0 1 3.600 0V9h.4V5.300a1.800 1.800 0 0 1 3.500 0V9.500h.4V7.300a1.700 1.700 0 0 1 3.200 0V15c0 4.500-3 7-7.500 7S5 19.500 5 15.500c0-.8 0-1 .5-1.300h6.200v-1.900H7.500C6 12.300 5 11.500 5 10Z",
  darkness: "M15.500 2.500a10 10 0 1 0 6 13.500A8.500 8.500 0 0 1 15.500 2.500Z",
  metal: "M7 2.500h10L22.500 12 17 21.500H7L1.500 12 7 2.500Zm5 5a4.500 4.500 0 1 0 0 9 4.500 4.500 0 0 0 0-9Z",
  dragon: "M2 4c5 0 8 1.500 10 5 2-3.500 5-5 10-5-1 3-2.500 4.500-5 5.500 2 .5 3 1.500 3.500 3.500-3-.5-5 0-6 2L12 22l-2.500-7c-1-2-3-2.500-6-2 .5-2 1.500-3 3.500-3.500C4.500 8.500 3 7 2 4Z",
  colorless: "m12 1.500 2.400 6.300 6.700-1.100-4.200 5.300 4.200 5.300-6.700-1.100L12 22.500l-2.400-6.300-6.700 1.100L7.100 12 2.900 6.700l6.700 1.100L12 1.500Z",
};

const KIND: Record<string, string> = {
  Item: "M8 7V5.500A2.500 2.500 0 0 1 10.500 3h3A2.500 2.500 0 0 1 16 5.500V7h2.500A2.500 2.500 0 0 1 21 9.500V12h-7v-1.500h-4V12H3V9.500A2.500 2.500 0 0 1 5.500 7H8Zm2 0h4V5.500h-4V7ZM3 14h7v1.500h4V14h7v4.500a2.500 2.500 0 0 1-2.500 2.500h-13A2.500 2.500 0 0 1 3 18.500V14Z",
  Supporter: "M12 2.500a4.800 4.800 0 1 1 0 9.600 4.800 4.800 0 0 1 0-9.600ZM2.500 21.500c.3-5 3.500-7.600 9.500-7.600s9.200 2.600 9.500 7.600h-19Z",
  Stadium: "M12 2 22 8v2H2V8l10-6ZM4 12h3v6H4v-6Zm6.500 0h3v6h-3v-6ZM17 12h3v6h-3v-6ZM2 20h20v2.500H2V20Z",
  Tool: "M12 2 21 6v6c0 5-3.500 8.500-9 10.500C6.500 20.500 3 17 3 12V6l9-4Zm-1.300 5v3.700H7v2.600h3.700V17h2.600v-3.700H17v-2.600h-3.700V7h-2.600Z",
};

export function TypeGlyph({ type }: { type: EnergyType }) {
  return <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" fill-rule="evenodd" d={TYPE[type]} /></svg>;
}

export function KindGlyph({ card }: { card: Card }) {
  if (card.type) return <TypeGlyph type={card.type} />;
  return <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" fill-rule="evenodd" d={KIND[card.sub] ?? TYPE.colorless} /></svg>;
}

/** An energy symbol as printed: a coloured disc. */
export function Orb({ type, title }: { type: EnergyType; title?: string }) {
  return <span class="orb" data-type={type} title={title ?? type}><TypeGlyph type={type} /></span>;
}

const ICON = {
  undo: "M9 5 4 10l5 5v-3.500h5a3.500 3.500 0 0 1 0 7H9V21h5a6 6 0 0 0 0-12H9V5Z",
  redo: "m15 5 5 5-5 5v-3.500h-5a3.500 3.500 0 0 0 0 7h5V21h-5a6 6 0 0 1 0-12h5V5Z",
  play: "M6 3.500v17L20.500 12 6 3.500Z",
  pause: "M5.500 4h4.500v16H5.500V4ZM14 4h4.500v16H14V4Z",
  save: "M5 3h14v18l-7-5-7 5V3Z",
  menu: "M3 5h18v2.500H3V5Zm0 5.800h18v2.400H3v-2.400ZM3 16.500h18V19H3v-2.500Z",
  close: "m5.500 3.500 6.500 6.500 6.500-6.500 2 2L14 12l6.500 6.500-2 2L12 14l-6.500 6.500-2-2L10 12 3.500 5.500l2-2Z",
  eye: TYPE.psychic,
  energy: TYPE.lightning,
  person: KIND.Supporter!,
  log: "M4 3h16v18H4V3Zm3 4v2h10V7H7Zm0 4v2h10v-2H7Zm0 4v2h6v-2H7Z",
  gear: "m10 2-.6 2.700-1.900 1.100-2.600-.9-2 3.500 2 1.800v2.200l-2 1.800 2 3.500 2.600-.9 1.900 1.100L10 22h4l.6-2.700 1.900-1.100 2.600.9 2-3.500-2-1.800v-2.200l2-1.800-2-3.500-2.600.9-1.900-1.100L14 2h-4Zm2 6.500a3.500 3.500 0 1 1 0 7 3.500 3.500 0 0 1 0-7Z",
  back: "m15.500 3 3 3-6 6 6 6-3 3-9-9 9-9Z",
  on: "m8.500 3-3 3 6 6-6 6 3 3 9-9-9-9Z",
  check: "m4 12.500 2.200-2.200 3.800 3.800L18 6l2.200 2.200L10 18.500l-6-6Z",
  swap: "M7 3 2 8l5 5V9.500h13v-3H7V3Zm10 8v3.500H4v3h13V21l5-5-5-5Z",
};
export type IconName = keyof typeof ICON;
export function Icon({ name }: { name: IconName }) {
  return <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" fill-rule="evenodd" d={ICON[name]} /></svg>;
}
