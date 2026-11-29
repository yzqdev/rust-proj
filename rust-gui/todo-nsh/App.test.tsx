// The app's flows, with the steps a user takes.
import { expect, open, test } from "nsh/test";

test("adds a task, and a blank title cannot be added", async () => {
  const app = await open("./App.tsx", { storage: { todos: "[]" } });
  expect(app.enabled("role:button[Add]")).toBe(false);
  await app.type("text:New task", "Ship it");
  await app.press("role:button[Add]");
  await app.waitFor("Ship it");
  expect(app.value("text:New task")).toBe("");
});

test("a task's switch changes the list behind it", async () => {
  const app = await open("./App.tsx", {
    storage: { todos: '[{"id":1,"title":"Write the first page","done":false}]' },
  });
  await app.press("Write the first page");
  await app.waitFor("role:switch");
  await app.press("role:switch");
  await app.back();
  await app.waitFor("role:button[Write the first page Done]");
});

test("removing asks first, and only Remove removes", async () => {
  const app = await open("./App.tsx", {
    storage: { todos: '[{"id":1,"title":"Read the coding guides","done":true}]' },
  });
  await app.press("Read the coding guides");
  await app.waitFor("role:button[Remove]");
  app.onDialog((dialog) => {
    expect(dialog.title).toBe("Remove this task?");
    return "Remove";
  });
  await app.press("role:button[Remove]");
  await app.waitFor("Read the coding guides", { state: "gone" });
  expect(app.dialogs().length).toBe(1);
});

test("settings can hide completed tasks", async () => {
  const app = await open("./App.tsx", {
    storage: {
      todos: '[{"id":1,"title":"Done task","done":true},{"id":2,"title":"Open task","done":false}]',
    },
  });
  await app.waitFor("Done task");
  await app.press("text:Settings");
  await app.waitFor("id:show-completed-switch");
  await app.press("id:show-completed-switch");
  await app.back();
  await app.waitFor("Open task");
  expect(app.count("text:Done task")).toBe(0);
});
