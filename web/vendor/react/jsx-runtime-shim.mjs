import * as React from "./react.bundle.mjs";

const createjsx = (type, props, key) => {
  const config = { ...(props || {}) };
  if (key !== undefined) config.key = key;
  return React.createElement(type, config);
};

export const Fragment = React.Fragment;
export const jsx = createjsx;
export const jsxs = createjsx;
