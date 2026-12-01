const refuse = function () {
  throw new EvalError("a plugin runs no code made from text");
};

function fix(holder, key, value) {
  Object.defineProperty(holder, key, {
    value,
    writable: false,
    enumerable: false,
    configurable: false,
  });
}

fix(refuse, "prototype", Function.prototype);
for (const made of [function () {}, function* () {}, async function () {}, async function* () {}]) {
  fix(Object.getPrototypeOf(made), "constructor", refuse);
}
fix(globalThis, "Function", refuse);
fix(globalThis, "eval", refuse);
fix(globalThis, "blossom", Object.freeze(globalThis.blossom));
