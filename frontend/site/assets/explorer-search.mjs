import { searchInput } from './explorer-core.mjs';

const form = document.querySelector('#explorer-search');
const input = document.querySelector('#explorer-query');
if (!(form instanceof HTMLFormElement) || !(input instanceof HTMLInputElement)) throw new Error('Missing search markup');

input.addEventListener('input', () => input.setCustomValidity(''));
form.addEventListener('submit', event => {
  event.preventDefault();
  try {
    const query = searchInput(input.value);
    location.assign(`/bitcoin-explorer/?${new URLSearchParams({ q: query })}`);
  } catch {
    input.setCustomValidity('Enter a Bitcoin mainnet address, transaction ID, block hash or block height. Never enter wallet secrets.');
    input.reportValidity();
  }
});

// Reveal small, static homepage elements once; content stays visible without JS.
const motion = matchMedia('(prefers-reduced-motion: reduce)');
if (!motion.matches && 'IntersectionObserver' in window) {
  const targets = document.querySelectorAll('#main .principles, #main .section-head, #main .product-card, #main .tool-category > h3, #main .trust-item, #main .cta-section');
  const observer = new IntersectionObserver(entries => {
    for (const entry of entries) {
      if (!entry.isIntersecting) continue;
      observer.unobserve(entry.target);
      if (!motion.matches && entry.target instanceof HTMLElement && typeof entry.target.animate === 'function') {
        entry.target.animate([{ opacity: .4, transform: 'translateY(12px)' }, { opacity: 1, transform: 'none' }], { duration: 400, easing: 'ease-out' });
      }
    }
  }, { threshold: .12 });
  targets.forEach(target => observer.observe(target));
  const stop = () => {
    observer.disconnect();
    targets.forEach(target => target.getAnimations().forEach(animation => animation.cancel()));
  };
  motion.addEventListener('change', stop, { once: true });
  window.addEventListener('pagehide', stop, { once: true });
}
