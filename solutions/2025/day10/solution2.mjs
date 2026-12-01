import fs from "fs";
import path from "path";

const findBestCombination = (machine, buttonIndex = 0) => {
  let i;

  for (i = 0; i < machine.currentJoltage.length; i++) {
    if (machine.currentJoltage[i] > machine.expectedJoltage[i]) return Infinity;
    if (machine.currentJoltage[i] < machine.expectedJoltage[i]) break;
  }
  if (i === machine.currentJoltage.length) return 0;

  if (buttonIndex >= machine.buttons.length) return Infinity;

  let maxPresses = Infinity;

  machine.buttons[buttonIndex].forEach((joltage) => {
    const remaining =
      machine.expectedJoltage[joltage] - machine.currentJoltage[joltage];
    maxPresses = Math.min(maxPresses, remaining);
  });

  let result = Infinity;

  for (i = 0; i <= maxPresses; i++) {
    const newConfig = {
      ...machine,
      currentJoltage: [...machine.currentJoltage],
    };
    newConfig.buttons[buttonIndex].forEach((joltage) => {
      newConfig.currentJoltage[joltage] += i;
    });

    result = Math.min(
      result,
      i + findBestCombination(newConfig, buttonIndex + 1)
    );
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
      buttons: [],
      expectedJoltage: [],
      currentJoltage: [],
    };

    const buttons = line.match(/\((\d|\,|\s)+\)/g);
    buttons.forEach((button) => {
      machineConfig.buttons.push(button.match(/\d+/g).map((n) => Number(n)));
    });

    const joltage = line.match(/\{(\d|\s|\,)+\}/)[0];
    machineConfig.expectedJoltage = joltage.match(/\d+/g).map((n) => Number(n));
    machineConfig.currentJoltage = Array(
      machineConfig.expectedJoltage.length
    ).fill(0);

    return machineConfig;
  });

let result = 0;

machines.forEach((machine, i) => {
  console.log(`${i + 1}/${machines.length}`);
  result += findBestCombination(machine);
});

console.log(result);
