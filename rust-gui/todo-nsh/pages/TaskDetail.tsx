// A page: a controlled switch, and a system alert before a removal that cannot be undone.
import { Picker, signal, Text, View } from "nsh";
import { AlertDialog, Button, NavPage, Switch } from "nsh/base";
import { Header } from "../components/Header";
import { nav } from "../nav";
import { allSettings } from "../settings";
import { removeTask, setTaskDone, taskById } from "../store";

export function TaskDetail(props: { id: number }) {
  // A closure, so the task is read where it is used and follows the store.
  const task = () => taskById(props.id);
  const fileMessage = signal("");
  const fileText = signal("");
  const readFile = async () => {
    fileMessage.set("");
    try {
      const [picked] = await Picker.pickFiles({
        filters: [{ name: "Text files", extensions: ["txt", "md", "json"] }],
        maxSize: 2 * 1024 * 1024,
      });
      if (!picked) return;
      if (picked.status === "tooLarge" || !picked.file) {
        fileText.set("");
        fileMessage.set(`${picked.name} is too large to read`);
        return;
      }
      const text = await picked.file.text();
      fileText.set(text);
      fileMessage.set(`Read ${picked.name} (${picked.size} bytes)`);
    } catch (error) {
      fileText.set("");
      fileMessage.set(error instanceof Error ? error.message : String(error));
    }
  };
  const confirmRemove = async () => {
    if (!allSettings().confirmRemove) {
      nav.pop();
      removeTask(props.id);
      return;
    }
    const { action } = await AlertDialog.show({
      title: "Remove this task?",
      actions: [
        { id: "cancel", label: "Cancel", role: "cancel" },
        { id: "remove", label: "Remove", role: "destructive" },
      ],
    });
    if (action !== "remove") return;
    nav.pop();
    removeTask(props.id);
  };
  return (
    <NavPage title="Task" header={<Header title="Task" />}>
      <View class="flex-1 gap-4 p-4 pb-[env(safe-area-inset-bottom)]">
        <Text class="text-lg text-foreground">{task()?.title}</Text>
        <Switch
          checked={task()?.done ?? false}
          onChange={({ checked }) => setTaskDone(props.id, checked)}
          class="flex-row items-center gap-3"
          trackClass="w-11 rounded-full bg-muted p-0.5 transition-colors checked:bg-primary"
          thumbClass="size-5 rounded-full bg-background transition-transform checked:translate-x-5"
        >
          <Text class="text-foreground">Done</Text>
        </Switch>
        <Button onPress={readFile} class="self-start rounded-(--radius) border border-border px-4 py-2 active:opacity-60">
          <Text class="text-foreground">Read file</Text>
        </Button>
        <If when={fileMessage() !== ""}>
          <Text class="text-muted-foreground">{fileMessage()}</Text>
        </If>
        <If when={fileText() !== ""}>
          <View class="rounded-(--radius) border border-border p-3">
            <Text class="text-foreground">{fileText().slice(0, 2000)}</Text>
          </View>
        </If>
        <Button onPress={confirmRemove} class="self-start rounded-(--radius) border border-destructive px-4 py-2 active:opacity-60">
          <Text class="text-destructive">Remove</Text>
        </Button>
      </View>
    </NavPage>
  );
}
