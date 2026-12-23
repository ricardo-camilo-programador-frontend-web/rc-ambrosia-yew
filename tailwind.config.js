/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./index.html", "./src/**/*.rs"],
  theme: {
    extend: {
      colors: {
        ambrosia: {
          butter: "var(--butter)",
          flesh: "var(--flesh)",
          blush: "var(--blush)",
          wine: "var(--wine)",
          leaf: "var(--leaf)",
          seed: "var(--seed)"
        }
      },
      fontFamily: {
        sans: ["var(--font)"]
      }
    }
  },
  plugins: []
};
