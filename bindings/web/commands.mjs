import * as machine from './machine.js';
import { dispatch as execute } from './dispatch.mjs';

export function commands() {
  machine.ready();
  return JSON.parse(machine.command_table());
}

export function dispatch(request, ports) {
  machine.ready();
  return execute(machine, request, ports);
}
