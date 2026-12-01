import fs from "fs";
import path from "path";

const findBestCombination = (machine) => {
  const visitedStates = new Set();
  const statesToCheck = [machine];
  let result = Infinity;

  while (statesToCheck.length > 0) {
    const state = statesToCheck.shift();
    const stateKey = state.currentState.join("");

    if (stateKey === state.expectedState) {
      result = Math.min(result, state.totalButtonPresses);
      continue;
    }

    if (visitedStates.has(stateKey)) {
      continue;
    }

    visitedStates.add(stateKey);

    state.buttons.forEach((button) => {
      const newState = structuredClone(state);
      newState.totalButtonPresses++;
      button.forEach((light) => {
        newState.currentState[light] =
          newState.currentState[light] === "#" ? "." : "#";
      });

      statesToCheck.push(newState);
    });
  }

  return result;
};

const machines = fs
  .readFileSync(path.join(import.meta.dirname, "input.txt"))
  .toString()
  .trim()
  .split("\n")
  .map((line) => {
    const machineConfig = {
      totalLights: 0,
      currentState: "",
      expectedState: "",
      totalButtonPresses: 0,
      buttons: [],
      joltage: [],
    };

    const lights = line.match(/(\.|#)+/)[0];
    machineConfig.totalLights = lights.length;
    machineConfig.currentState = Array(lights.length).fill(".");
    machineConfig.expectedState = lights;

    const buttons = line.match(/\((\d|\,|\s)+\)/g);
    buttons.forEach((button) => {
      machineConfig.buttons.push(button.match(/\d+/g).map((n) => Number(n)));
    });

    const joltage = line.match(/\{(\d|\s|\,)+\}/)[0];
    machineConfig.joltage = joltage.match(/\d+/g).map((n) => Number(n));

    return machineConfig;
  });

let result = 0;

machines.forEach((machine) => {
  result += findBestCombination(machine);
});

console.log(result);
