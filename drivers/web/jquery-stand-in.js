// A stand-in for the few calls of jQuery that a saved page makes in its own
// scripts, for a copy that was saved without the library. It is put into the
// page before the page's scripts. It knows no chess.
(() => {
  class Picked {
    constructor(list) {
      this.list = list;
      this.length = list.length;
    }
    each(change) {
      this.list.forEach(change);
      return this;
    }
    on(type, inner, handler) {
      if (handler === undefined) [inner, handler] = [null, inner];
      return this.each((element) =>
        element.addEventListener(type, (event) => {
          const hit = inner ? event.target.closest(inner) : element;
          if (!hit || (inner && !element.contains(hit))) return;
          if (handler.call(hit, event) === false) {
            event.preventDefault();
            event.stopPropagation();
          }
        }),
      );
    }
    attr(name, value) {
      if (value === undefined) return this.list[0]?.getAttribute(name) ?? undefined;
      return this.each((e) => e.setAttribute(name, value));
    }
    css(name, value) {
      if (typeof name === "object") {
        for (const [key, each] of Object.entries(name)) this.css(key, each);
        return this;
      }
      if (value !== undefined) return this.each((e) => e.style.setProperty(name, value));
      return this.list[0] && getComputedStyle(this.list[0]).getPropertyValue(name);
    }
    addClass(names) {
      return this.each((e) => e.classList.add(...names.split(" ").filter(Boolean)));
    }
    removeClass(names) {
      return this.each((e) => e.classList.remove(...names.split(" ").filter(Boolean)));
    }
    hide() {
      return this.each((e) => (e.style.display = "none"));
    }
    show() {
      return this.each((e) => {
        e.style.display = "";
        if (getComputedStyle(e).display !== "none") return;
        const plain = document.body.appendChild(document.createElement(e.tagName));
        e.style.display = getComputedStyle(plain).display;
        plain.remove();
      });
    }
    append(html) {
      return this.each((e) => e.insertAdjacentHTML("beforeend", html));
    }
    eq(at) {
      return new Picked(this.list.slice(at, at + 1));
    }
    height() {
      return this.list[0]?.getBoundingClientRect().height;
    }
    scrollTop(value) {
      if (value === undefined) return window.scrollY;
      window.scrollTo(window.scrollX, value);
      return this;
    }
  }
  const pick = (what) =>
    new Picked(typeof what === "string" ? [...document.querySelectorAll(what)] : [what]);
  window.$ = window.jQuery = pick;
})();
