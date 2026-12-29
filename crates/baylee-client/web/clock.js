// The clock of a hidden page (`boot.js`): told that the page is hidden, it beats
// four times a second until it is told that the page is seen again.
let beating = 0;
onmessage = ({ data: hidden }) => {
  clearInterval(beating);
  beating = hidden ? setInterval(() => postMessage(null), 250) : 0;
};
