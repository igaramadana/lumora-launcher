export const MAPPERS = [
  'KEYBOARD',
  'MOUSE_BUTTON',
  'MOUSE_WHEEL',
  'PAD_DIGITALBUTTON',
  'PAD_ANALOGBUTTON',
] as const

const FIVEM_KEYS: Record<string, string> = {
  Escape: 'ESCAPE',
  Minus: 'MINUS',
  Equal: 'EQUALS',
  Backspace: 'BACK',
  Tab: 'TAB',
  BracketLeft: 'LBRACKET',
  BracketRight: 'RBRACKET',
  Enter: 'RETURN',
  ControlLeft: 'LCONTROL',
  ControlRight: 'RCONTROL',
  Semicolon: 'SEMICOLON',
  Quote: 'APOSTROPHE',
  Backquote: 'GRAVE',
  ShiftLeft: 'LSHIFT',
  ShiftRight: 'RSHIFT',
  Backslash: 'BACKSLASH',
  Comma: 'COMMA',
  Period: 'PERIOD',
  Slash: 'SLASH',
  AltLeft: 'LMENU',
  AltRight: 'RMENU',
  Space: 'SPACE',
  CapsLock: 'CAPITAL',
  NumLock: 'NUMLOCK',
  ScrollLock: 'SCROLL',
  NumpadMultiply: 'MULTIPLY',
  NumpadSubtract: 'SUBTRACT',
  NumpadAdd: 'ADD',
  NumpadDecimal: 'DECIMAL',
  NumpadDivide: 'DIVIDE',
  NumpadEnter: 'NUMPADENTER',
  NumpadEqual: 'NUMPADEQUALS',
  NumpadComma: 'NUMPADCOMMA',
  Pause: 'PAUSE',
  PrintScreen: 'SYSRQ',
  Home: 'HOME',
  ArrowUp: 'UP',
  PageUp: 'PRIOR',
  ArrowLeft: 'LEFT',
  ArrowRight: 'RIGHT',
  End: 'END',
  ArrowDown: 'DOWN',
  PageDown: 'NEXT',
  Insert: 'INSERT',
  Delete: 'DELETE',
  MetaLeft: 'LWIN',
  MetaRight: 'RWIN',
  ContextMenu: 'APPS',
}

export function fivemKeyName(code: string): string {
  const keyMatch = /^Key([A-Z])$/.exec(code)
  if (keyMatch) return keyMatch[1]
  const digitMatch = /^Digit([0-9])$/.exec(code)
  if (digitMatch) return digitMatch[1]
  const numpadMatch = /^Numpad([0-9])$/.exec(code)
  if (numpadMatch) return `NUMPAD${numpadMatch[1]}`
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code
  return FIVEM_KEYS[code] ?? ''
}
