import { Clipboard, Notifications, Picker, signal, Text, View } from "nsh";
import { Button, Input, NavPage, Switch } from "nsh/base";
import { Header } from "../components/Header";
import {
  allSettings,
  resetSettings,
  setAppearance,
  setConfirmRemove,
  setShowCompleted,
  type Appearance,
} from "../settings";

function errorText(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

export function SettingsPage() {
  const status = signal("");
  const clipboardDraft = signal("");
  const pickedFile = signal("");
  const notificationStatus = signal("");

  const chooseAppearance = (appearance: Appearance) => {
    setAppearance(appearance);
    status.set(`Appearance: ${appearance}`);
  };

  const copyClipboard = async () => {
    status.set("");
    try {
      const result = await Clipboard.writeText(clipboardDraft());
      status.set(`Clipboard write: ${result}`);
    } catch (error) {
      status.set(errorText(error));
    }
  };

  const readClipboard = async () => {
    status.set("");
    try {
      clipboardDraft.set(await Clipboard.readText());
      status.set("Clipboard read");
    } catch (error) {
      status.set(errorText(error));
    }
  };

  const sendNotification = async () => {
    notificationStatus.set("");
    try {
      const permission = await Notifications.requestPermission();
      const shown = await Notifications.show({
        id: "settings-example",
        title: "Todo NSH",
        body: "This is a notification from Settings.",
        silent: false,
      });
      notificationStatus.set(`Permission: ${permission}; shown: ${shown}`);
    } catch (error) {
      notificationStatus.set(errorText(error));
    }
  };

  const pickTextFile = async () => {
    pickedFile.set("");
    try {
      const [picked] = await Picker.pickFiles({
        filters: [{ name: "Text files", extensions: ["txt", "md", "json"] }],
        maxSize: 2 * 1024 * 1024,
      });
      if (!picked) {
        pickedFile.set("No file picked");
        return;
      }
      pickedFile.set(`${picked.name} (${picked.size} bytes, ${picked.status})`);
    } catch (error) {
      pickedFile.set(errorText(error));
    }
  };

  const reset = () => {
    resetSettings();
    status.set("Settings reset");
  };

  return (
    <NavPage title="Settings" header={<Header title="Settings" />}>
      <View class="flex-1 gap-4 p-4 pb-[env(safe-area-inset-bottom)]">
        <View class="gap-2">
          <Text class="text-lg font-semibold text-foreground">Appearance</Text>
          <View class="flex-row gap-2">
            <Button testID="appearance-system" onPress={() => chooseAppearance("system")} class="rounded-(--radius) border border-border px-3 py-2 active:opacity-60">
              <Text class="text-foreground">{allSettings().appearance === "system" ? "System ✓" : "System"}</Text>
            </Button>
            <Button testID="appearance-light" onPress={() => chooseAppearance("light")} class="rounded-(--radius) border border-border px-3 py-2 active:opacity-60">
              <Text class="text-foreground">{allSettings().appearance === "light" ? "Light ✓" : "Light"}</Text>
            </Button>
            <Button testID="appearance-dark" onPress={() => chooseAppearance("dark")} class="rounded-(--radius) border border-border px-3 py-2 active:opacity-60">
              <Text class="text-foreground">{allSettings().appearance === "dark" ? "Dark ✓" : "Dark"}</Text>
            </Button>
          </View>
        </View>

        <Switch
          testID="show-completed-switch"
          checked={allSettings().showCompleted}
          onChange={({ checked }) => setShowCompleted(checked)}
          class="flex-row items-center gap-3"
        >
          <Text class="text-foreground">Show completed tasks</Text>
        </Switch>

        <Switch
          testID="confirm-remove-switch"
          checked={allSettings().confirmRemove}
          onChange={({ checked }) => setConfirmRemove(checked)}
          class="flex-row items-center gap-3"
        >
          <Text class="text-foreground">Ask before removing</Text>
        </Switch>

        <View class="gap-2">
          <Text class="text-lg font-semibold text-foreground">Clipboard</Text>
          <Input
            testID="clipboard-input"
            value={clipboardDraft()}
            onChange={({ value }) => clipboardDraft.set(value)}
            placeholder="Text to copy"
            class="rounded-(--radius) border border-input px-3 py-2 text-foreground"
          />
          <View class="flex-row gap-2">
            <Button testID="copy-clipboard" onPress={copyClipboard} class="rounded-(--radius) bg-primary px-4 py-2 active:opacity-60">
              <Text class="text-primary-foreground">Copy</Text>
            </Button>
            <Button testID="read-clipboard" onPress={readClipboard} class="rounded-(--radius) border border-border px-4 py-2 active:opacity-60">
              <Text class="text-foreground">Read</Text>
            </Button>
          </View>
        </View>

        <View class="gap-2">
          <Text class="text-lg font-semibold text-foreground">Notification</Text>
          <Button testID="notification-button" onPress={sendNotification} class="self-start rounded-(--radius) border border-border px-4 py-2 active:opacity-60">
            <Text class="text-foreground">Send test notification</Text>
          </Button>
          <If when={notificationStatus() !== ""}>
            <Text class="text-muted-foreground">{notificationStatus()}</Text>
          </If>
        </View>

        <View class="gap-2">
          <Text class="text-lg font-semibold text-foreground">Local file picker</Text>
          <Button testID="pick-file-button" onPress={pickTextFile} class="self-start rounded-(--radius) border border-border px-4 py-2 active:opacity-60">
            <Text class="text-foreground">Pick text file</Text>
          </Button>
          <If when={pickedFile() !== ""}>
            <Text class="text-muted-foreground">{pickedFile()}</Text>
          </If>
        </View>

        <Button testID="reset-settings" onPress={reset} class="self-start rounded-(--radius) border border-destructive px-4 py-2 active:opacity-60">
          <Text class="text-destructive">Reset settings</Text>
        </Button>

        <If when={status() !== ""}>
          <Text class="text-muted-foreground">{status()}</Text>
        </If>
      </View>
    </NavPage>
  );
}
