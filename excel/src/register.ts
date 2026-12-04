import { load } from "../../wasm/js/cgt.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const registrations = {
  BLUE_RED_STRING_VALUE: functions.blue_red_string_value,
  GREEN_TREE_VALUE: functions.green_tree_value,
  GREEN_GRAPH_VALUE: functions.green_graph_value,
  NIM_PRODUCT: functions.nim_product,
  NIM_SQUARE: functions.nim_square,
  NIM_POWER: functions.nim_power,
  NIM_INVERSE: functions.nim_inverse,
  NIM_SQRT: functions.nim_sqrt,
  NIM_TRACE: functions.nim_trace,
  NIM_ORDER: functions.nim_order,
  NIM_DISCRETE_LOG: functions.nim_discrete_log,
  NIM_IS_PRIMITIVE: functions.nim_is_primitive,
  NIM_PRODUCT_128: functions.nim_product_128,
  NIM_SQUARE_128: functions.nim_square_128,
  NIM_POWER_128: functions.nim_power_128,
  NIM_INVERSE_128: functions.nim_inverse_128,
  LASKER_NIM_GRUNDY: functions.lasker_nim_grundy,
  NIM_WINNING_MOVE: functions.nim_winning_move,
  MISERE_NIM_IS_P_POSITION: functions.misere_nim_is_p_position,
  MOORE_NIM_IS_P_POSITION: functions.moore_nim_is_p_position,
  STAIRCASE_NIM_WINNING_MOVE: functions.staircase_nim_winning_move,
  LASKER_NIM_IS_P_POSITION: functions.lasker_nim_is_p_position,
  OCTAL_GRUNDY: functions.octal_grundy,
  OCTAL_PERIOD: functions.octal_period,
  HEX_GRUNDY: functions.hex_grundy,
  SUBTRACTION_GRUNDY: functions.subtraction_grundy,
  SUBTRACTION_PERIOD: functions.subtraction_period,
  BIRTHDAY: functions.birthday,
  SIMPLEST_BETWEEN: functions.simplest_between,
  SIGN_EXPANSION: functions.sign_expansion,
  FROM_SIGN_EXPANSION: functions.from_sign_expansion,
  CANONICAL_OPTIONS: functions.canonical_options,
  THERMOGRAPH_OF_NUMBER: functions.thermograph_of_number,
  THERMOGRAPH: functions.thermograph,
  WYTHOFF_PAIR: functions.wythoff_pair,
  IS_WYTHOFF_P_POSITION: functions.is_wythoff_p_position,
  WYTHOFF_WINNING_MOVE: functions.wythoff_winning_move,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_cgt_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
