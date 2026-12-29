import { createCn } from "cn/config";

export const cn = createCn({
  extend: {
    classGroups: {
      "font-size": [{ text: ["11", "13", "15", "18", "21"] }],
      rounded: [{ rounded: ["3", "5", "8", "13"] }],
    },
  },
});
