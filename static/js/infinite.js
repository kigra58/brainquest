/* Infinite scroll for any list: it draws a page of rows, then more as the reader nears the end.
   const show = BQInfinite(ul, { row: (item) => li, empty: "Nothing here." });
   show(items);  Call again when the data changes; the rows reached and the scroll position stay. */
window.BQInfinite = (list, { row, empty = "Nothing here yet.", size = 10 }) => {
  let items = [], count = size;
  const end = document.createElement("li");
  end.className = "list-end";
  end.setAttribute("aria-hidden", "true");
  const watcher = new IntersectionObserver(([entry]) => {
    if (!entry.isIntersecting || count >= items.length) return;
    count += size;
    draw();
  }, { root: list, rootMargin: "0px 0px 120px" });
  const draw = () => {
    const top = list.scrollTop;
    watcher.disconnect();
    list.replaceChildren(...items.slice(0, count).map(row));
    if (!items.length) list.append(Object.assign(document.createElement("li"), { className: "empty", textContent: empty }));
    if (count < items.length) {
      list.append(end);
      watcher.observe(end);
    }
    list.scrollTop = top;
  };
  list.classList.add("is-infinite");
  return (next) => {
    items = next;
    draw();
  };
};
