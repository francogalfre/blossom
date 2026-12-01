const largestEventInCharacters = 16 * 1024 * 1024;
const boundaryOfAnEvent = "\n\n";
const prefixOfData = "data:";
const carriageReturn = "\r";

export async function* eventsOf(body: ReadableStream<Uint8Array>): AsyncGenerator<unknown> {
  const decoder = new TextDecoder();
  let buffer = "";
  let heldCarriageReturn = "";
  for await (const chunk of body) {
    let text = heldCarriageReturn + decoder.decode(chunk, { stream: true });
    heldCarriageReturn = text.endsWith(carriageReturn) ? carriageReturn : "";
    text = text.slice(0, text.length - heldCarriageReturn.length);
    const searchedUpTo = Math.max(0, buffer.length - 1);
    buffer += text.replaceAll("\r\n", "\n").replaceAll(carriageReturn, "\n");
    let boundary = buffer.indexOf(boundaryOfAnEvent, searchedUpTo);
    while (boundary !== -1) {
      const event = dataOf(buffer.slice(0, boundary));
      buffer = buffer.slice(boundary + boundaryOfAnEvent.length);
      if (event !== undefined) {
        yield event;
      }
      boundary = buffer.indexOf(boundaryOfAnEvent);
    }
    if (buffer.length > largestEventInCharacters) {
      throw new Error("an event of the service is too large");
    }
  }
  const lastEvent = dataOf(buffer);
  if (lastEvent !== undefined) {
    yield lastEvent;
  }
}

function dataOf(block: string): unknown {
  const data = block
    .split("\n")
    .filter((line) => line.startsWith(prefixOfData))
    .map((line) => line.slice(prefixOfData.length).trimStart())
    .join("\n");
  if (data === "") {
    return undefined;
  }
  try {
    return JSON.parse(data);
  } catch {
    return undefined;
  }
}
