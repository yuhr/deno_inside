import { op_hello } from "ext:core/ops"

Object.defineProperty(globalThis, "op_hello", {
	value: op_hello,
	configurable: false,
	enumerable: true,
	writable: false,
})