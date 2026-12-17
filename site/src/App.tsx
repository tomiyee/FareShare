import { useEffect } from "react";

/**
 * Pointer-tracked lighting: sets --mx/--my on the panel under the pointer so
 * its highlight follows the pointer. Off when the user prefers reduced motion.
 */
function usePanelLighting() {
  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const onMove = (e: PointerEvent) => {
      const panel = (e.target as Element | null)?.closest<HTMLElement>(".panel");
      if (!panel) return;
      const rect = panel.getBoundingClientRect();
      panel.style.setProperty("--mx", `${e.clientX - rect.left}px`);
      panel.style.setProperty("--my", `${e.clientY - rect.top}px`);
    };
    document.addEventListener("pointermove", onMove);
    return () => document.removeEventListener("pointermove", onMove);
  }, []);
}

const features = [
  {
    title: "Groups for every occasion",
    body: "Trips, flats, dinners. Keep each set of shared costs in its own group.",
  },
  {
    title: "Split it your way",
    body: "Split evenly or set a custom amount for each person, expense by expense.",
  },
  {
    title: "Any currency",
    body: "Balances are kept per currency, so nobody loses out on exchange rates.",
  },
  {
    title: "Settle up cleanly",
    body: "See who owes whom at a glance and record payments as they happen.",
  },
];

const balances = [
  { name: "Alex", amount: 42.5 },
  { name: "Sam", amount: -18.25 },
  { name: "Jordan", amount: -24.25 },
];

/**
 * FareShare logo link to the home page.
 *
 * @example
 * <Logo />
 */
function Logo() {
  return (
    <a href="/" className="logo" aria-label="FareShare home">
      <img src="/favicon.svg" alt="" width={28} height={28} />
      FareShare
    </a>
  );
}

/**
 * Decorative glass panel that previews a group expense and balances.
 *
 * @example
 * <PreviewCard />
 */
function PreviewCard() {
  return (
    <div className="panel preview" aria-hidden="true">
      <div className="preview-head">
        <span>Lisbon trip</span>
        <span className="muted">EUR</span>
      </div>
      <div className="panel card preview-expense">
        <div>
          <strong>Dinner at Time Out Market</strong>
          <div className="muted small">Paid by Alex · split 3 ways</div>
        </div>
        <strong>€72.75</strong>
      </div>
      <div className="preview-balances">
        {balances.map((b) => (
          <div key={b.name} className="balance">
            <span>{b.name}</span>
            <span className={b.amount >= 0 ? "pos" : "neg"}>
              {b.amount >= 0 ? "gets back" : "owes"} €{Math.abs(b.amount).toFixed(2)}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}

/**
 * Landing page: nav, hero with preview panel, feature cards and footer.
 *
 * @example
 * <App />
 */
export default function App() {
  usePanelLighting();
  return (
    <>
      <header className="container nav">
        <Logo />
        <a href="#features" className="button nav-link">Features</a>
      </header>

      <main>
        <section className="container hero">
          <div>
            <p className="eyebrow">Coming soon to iOS and Android</p>
            <h1>Split shared expenses, without the awkward maths.</h1>
            <p className="lead">
              FareShare keeps track of who paid for what, so trips, flats and dinners with friends
              stay fair and settling up takes seconds.
            </p>
          </div>
          <PreviewCard />
        </section>

        <section id="features" className="container features">
          {features.map((f) => (
            <article key={f.title} className="panel card feature">
              <h2>{f.title}</h2>
              <p>{f.body}</p>
            </article>
          ))}
        </section>
      </main>

      <footer className="container footer">
        <span>© {new Date().getFullYear()} FareShare</span>
      </footer>
    </>
  );
}
