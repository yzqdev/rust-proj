// The app shell: the root and the navigation stack, no page logic.
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NavStack } from "nsh/base";
import { nav } from "./nav";
import { loadSettings } from "./settings";
import { loadTasks } from "./store";
import { TaskDetail } from "./pages/TaskDetail";
import { TaskList } from "./pages/TaskList";
import { SettingsPage } from "./pages/SettingsPage";

function App() {
  const ready = signal(false);
  void Promise.all([loadTasks(), loadSettings()]).then(() => ready.set(true));
  return (
    <View class="flex-1 bg-background">
      <If when={ready()}>
        <NavStack state={nav} class="flex-1">
          {(route) => {
            switch (route.name) {
              case "tasks":
                return <TaskList />;
              case "task":
                return <TaskDetail id={route.id} />;
              case "settings":
                return <SettingsPage />;
            }
          }}
        </NavStack>
      </If>
      <If when={!ready()}>
        <View class="flex-1 items-center justify-center">
          <Text class="text-muted-foreground">Loading…</Text>
        </View>
      </If>
    </View>
  );
}

mount(() => <Window id="main">{App}</Window>);
