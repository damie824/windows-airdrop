import { useState, useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

interface Peer {
  name: string;
  ip: string;
}

interface FileHeader {
  filename: string;
  filesize: number;
}

interface TransferRequest {
  sender_ip: string;
  header: FileHeader;
}

function App() {
  const [peers, setPeers] = useState<Peer[]>([]);
  const [isSearching, setIsSearching] = useState(false);
  const [isSending, setIsSending] = useState(false);
  const [sendingToIp, setSendingToIp] = useState<string | null>(null);
  const [transferRequest, setTransferRequest] =
    useState<TransferRequest | null>(null);

  useEffect(() => {
    const unlisten = listen<TransferRequest>(
      "request-file-transfer",
      (event) => {
        setTransferRequest(event.payload);
      }
    );

    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  const handleSearchPeers = async () => {
    setIsSearching(true);
    try {
      const foundPeers: Peer[] = await invoke("search_peers", {
        useBroadcastOption: true,
      });
      setPeers(foundPeers);
    } catch (error) {
      console.error("Failed to search for peers:", error);
      alert(`Error searching for peers: ${error}`);
    } finally {
      setIsSearching(false);
    }
  };

  const handleSendFile = async (targetIp: string) => {
    setIsSending(true);
    setSendingToIp(targetIp);
    try {
      const selectedPath = await open({
        multiple: false,
      });

      if (typeof selectedPath === "string") {
        await invoke("send_file", { targetIp, filePath: selectedPath });
        alert("File transfer initiated.");
      }
    } catch (error) {
      console.error("Failed to send file:", error);
      alert(`Error sending file: ${error}`);
    } finally {
      setIsSending(false);
      setSendingToIp(null);
    }
  };

  const handleAcceptTransfer = async () => {
    if (!transferRequest) return;

    try {
      await invoke("accept_transfer");
      alert("File transfer accepted. Receiving file...");
    } catch (error) {
      console.error("Failed to accept transfer:", error);
      alert(`Error accepting transfer: ${error}`);
    } finally {
      setTransferRequest(null);
    }
  };

  const handleRejectTransfer = async () => {
    if (!transferRequest) return;

    try {
      await invoke("reject_transfer");
      alert("File transfer rejected.");
    } catch (error) {
      console.error("Failed to reject transfer:", error);
      alert(`Error rejecting transfer: ${error}`);
    } finally {
      setTransferRequest(null);
    }
  };

  const formatBytes = (bytes: number, decimals = 2) => {
    if (bytes === 0) return "0 Bytes";
    const k = 1024;
    const dm = decimals < 0 ? 0 : decimals;
    const sizes = ["Bytes", "KB", "MB", "GB", "TB"];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(dm)) + " " + sizes[i];
  };

  return (
    <div className="container">
      <h1>Windows AirDrop</h1>
      <p>Find and send files to other devices on your network.</p>

      <button onClick={handleSearchPeers} disabled={isSearching}>
        {isSearching ? "Searching..." : "Search for Devices"}
      </button>

      <div className="peer-list">
        {peers.map((peer) => (
          <div key={peer.ip} className="peer-card">
            <h3>{peer.name}</h3>
            <p>{peer.ip}</p>
            <button
              onClick={() => handleSendFile(peer.ip)}
              disabled={isSending && sendingToIp === peer.ip}
            >
              {isSending && sendingToIp === peer.ip
                ? "Sending..."
                : "Send File"}
            </button>
          </div>
        ))}
      </div>

      {transferRequest && (
        <div className="modal-overlay">
          <div className="modal-content">
            <h2>Incoming File Transfer</h2>
            <p>
              From: {transferRequest.sender_ip}
              <br />
              File: {transferRequest.header.filename}
              <br />
              Size: {formatBytes(transferRequest.header.filesize)}
            </p>
            <div className="modal-actions">
              <button onClick={handleRejectTransfer}>Reject</button>
              <button onClick={handleAcceptTransfer}>Accept</button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
