import "./abort";
import { Awakening, CommandInvocation, CommandResult } from "../generated/contract";
import { JsonWriter } from "./json/writer";
import { fail, input, output } from "./memory";
import { Plugin } from "./plugin";

const ANSWERED: i32 = 0;
const FAILED: i32 = 1;
const UNFINISHED_CALL =
  "an earlier call to this plugin did not finish, so it has to be loaded again";
const UNREGISTERED = "the plugin did not register itself with register";
const UNREADABLE_INVOCATION = "the command it was asked for could not be read";
const NO_PANEL = "this plugin has no panel to show";

let registered: Plugin | null = null;
let isCalling = false;

export function register(plugin: Plugin): void {
  registered = plugin;
}

export function describe(): i32 {
  const plugin = entered();
  if (plugin === null) {
    return FAILED;
  }
  const writer = new JsonWriter();
  plugin.describe().encode(writer);
  return answered(writer.written());
}

export function indicator(): i32 {
  const plugin = entered();
  if (plugin === null) {
    return FAILED;
  }
  const said = plugin.indicator();
  if (said === null) {
    return answered("null");
  }
  const writer = new JsonWriter();
  said.encode(writer);
  return answered(writer.written());
}

export function command(): i32 {
  const plugin = entered();
  if (plugin === null) {
    return FAILED;
  }
  const invocation = CommandInvocation.decode(input());
  if (invocation === null) {
    return failed(UNREADABLE_INVOCATION);
  }
  const result = new CommandResult();
  result.panel = plugin.command(invocation.commandId);
  const writer = new JsonWriter();
  result.encode(writer);
  return answered(writer.written());
}

export function panel(): i32 {
  const plugin = entered();
  if (plugin === null) {
    return FAILED;
  }
  const shown = plugin.panel();
  if (shown === null) {
    return failed(NO_PANEL);
  }
  const writer = new JsonWriter();
  shown.encode(writer);
  return answered(writer.written());
}

export function wake(): i32 {
  const plugin = entered();
  if (plugin === null) {
    return FAILED;
  }
  const awakening = new Awakening();
  awakening.alert = plugin.wake();
  const writer = new JsonWriter();
  awakening.encode(writer);
  return answered(writer.written());
}

function entered(): Plugin | null {
  if (isCalling) {
    fail(UNFINISHED_CALL);
    return null;
  }
  const plugin = registered;
  if (plugin === null) {
    fail(UNREGISTERED);
    return null;
  }
  isCalling = true;
  return plugin;
}

function answered(json: string): i32 {
  isCalling = false;
  output(json);
  return ANSWERED;
}

function failed(reason: string): i32 {
  isCalling = false;
  fail(reason);
  return FAILED;
}
