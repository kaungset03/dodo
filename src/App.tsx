import { Button } from "@/components/ui/button";
import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";

const App = () => {
  const [text, setText] = useState<string | null>(null);
  const handleSelectFile = async () => {
    const file = await open({
      multiple: false,
      directory: false,
      filters: [
        {
          name: "Select your file",
          extensions: ["epub", "pdf", "docx", "txt"],
        },
      ],
    });
    const v = await invoke<string>("generate_audio", { path: file });
    setText(v);
  };
  return (
    <div className="flex flex-col overflow-y-auto w-full h-screen items-center justify-center p-8 gap-4">
      <Button onClick={handleSelectFile}>Click me</Button>
      {text && <p>{text}</p>}
    </div>
  );
};
export default App;
