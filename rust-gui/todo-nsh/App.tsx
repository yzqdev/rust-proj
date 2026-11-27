// The app shell: the root and the navigation stack, no page logic.
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NavStack } from "nsh/base";
import { nav } from "./nav";
import { loadTasks } from "./store";
import { TaskDetail } from "./pages/TaskDetail";
import { TaskList } from "./pages/TaskList";

function App() {
  const ready = signal(false);
  void loadTasks().then(() => ready.set(true));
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
