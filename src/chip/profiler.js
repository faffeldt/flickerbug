// Profiles firmware in a worker. Gets what `profile` takes and answers with `{ result }` or `{ error }`.

import { profile } from "./profile.js";

onmessage = ({ data }) => {
  try {
    postMessage({ result: profile(data) });
  } catch (error) {
    postMessage({ error: error.message });
  }
};
