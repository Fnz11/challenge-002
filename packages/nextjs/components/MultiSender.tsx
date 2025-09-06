import { useScaffoldWatchContractEvent, useScaffoldWriteContract } from "~~/hooks/scaffold-eth";
import { useState } from "react";
import { useWriteContract, useReadContract, useAccount } from "wagmi";
import { parseEther, formatEther, isAddress } from "viem";
import deployedContracts from "~~/contracts/deployedContracts";
import { PlusIcon, TrashIcon } from "@heroicons/react/24/outline";

const MultiSender = () => {
  const [token, setToken] = useState("0x980B62Da83eFf3D4576C647993b0c1D7faf17c73");
  const [recipients, setRecipients] = useState([{ address: "", amount: "" }]);
  const [isLoading, setIsLoading] = useState(false);

  const { address } = useAccount();
  const { writeContractAsync } = useScaffoldWriteContract("MultiSender");
  const { writeContractAsync: approveToken } = useWriteContract();

  const multiSenderAddress = deployedContracts[421614].MultiSender.address;

  // Token balance
  const { data: tokenBalance, refetch: refetchBalance } = useReadContract({
    address: token as `0x${string}`,
    abi: [
      {
        inputs: [{ name: "account", type: "address" }],
        name: "balanceOf",
        outputs: [{ name: "", type: "uint256" }],
        stateMutability: "view",
        type: "function",
      },
    ],
    functionName: "balanceOf",
    args: [address as `0x${string}`],
  });

  // Token symbol
  const { data: tokenSymbol } = useReadContract({
    address: token as `0x${string}`,
    abi: [
      {
        inputs: [],
        name: "symbol",
        outputs: [{ name: "", type: "string" }],
        stateMutability: "view",
        type: "function",
      },
    ],
    functionName: "symbol",
  });

  useScaffoldWatchContractEvent({
    contractName: "MultiSender",
    eventName: "BatchSent" as never,
    onLogs: () => {
      console.log("✅ Batch sent successfully!");
      setIsLoading(false);
    },
  });

  const addRecipient = () => {
    setRecipients([...recipients, { address: "", amount: "" }]);
  };

  const removeRecipient = (index: number) => {
    if (recipients.length > 1) {
      setRecipients(recipients.filter((_, i) => i !== index));
    }
  };

  const updateRecipient = (index: number, field: "address" | "amount", value: string) => {
    const newRecipients = [...recipients];
    newRecipients[index] = { ...newRecipients[index], [field]: value };
    setRecipients(newRecipients);
  };

  const getTotalAmount = () => {
    return recipients.filter(r => r.address && r.amount).reduce((sum, r) => sum + parseEther(r.amount || "0"), 0n);
  };

  const sendBatch = async () => {
    try {
      setIsLoading(true);
      
      const validRecipients = recipients.filter(r => isAddress(r.address) && parseFloat(r.amount) > 0);
      const totalAmount = getTotalAmount();

      if (tokenBalance && totalAmount > tokenBalance) {
        alert(`Insufficient balance! Need ${formatEther(totalAmount)} but have ${formatEther(tokenBalance)}`);
        setIsLoading(false);
        return;
      }

      // Approve tokens
      await approveToken({
        address: token as `0x${string}`,
        abi: [
          {
            inputs: [
              { name: "spender", type: "address" },
              { name: "amount", type: "uint256" },
            ],
            name: "approve",
            outputs: [{ name: "", type: "bool" }],
            stateMutability: "nonpayable",
            type: "function",
          },
        ],
        functionName: "approve",
        args: [multiSenderAddress, totalAmount],
      });

      // Send batch
      await writeContractAsync({
        functionName: "transferBatch",
        args: [token, validRecipients.map(r => r.address), validRecipients.map(r => parseEther(r.amount))],
      });

      setTimeout(() => refetchBalance(), 2000);
    } catch (error: any) {
      console.error("Transfer failed:", error);
      alert("Transfer failed: " + error.message);
      setIsLoading(false);
    }
  };

  const isValid = recipients.some(r => isAddress(r.address) && parseFloat(r.amount || "0") > 0);

  return (
    <div className="card bg-base-100/[40%] shadow-xl">
      <div className="card-body">
        <h2 className="card-title">Batch Token Sender</h2>
        
        {/* Token Address */}
        <div className="form-control">
          <label className="label">
            <span className="label-text">Token Address</span>
          </label>
          <input
            type="text"
            placeholder="0x..."
            value={token}
            onChange={e => setToken(e.target.value)}
            className="input input-bordered"
          />
        </div>

        {/* Balance Display */}
        {tokenBalance && (
          <div className="alert alert-info bg-base-200/[40%]">
            <span>
              Balance: {formatEther(tokenBalance)} {tokenSymbol || "tokens"}
            </span>
          </div>
        )}

        {/* Recipients */}
        <div className="form-control">
          <label className="label">
            <span className="label-text">Recipients</span>
          </label>
          <div className="space-y-2">
            {recipients.map((recipient, index) => (
              <div key={index} className="flex gap-2">
                <input
                  type="text"
                  placeholder="Address"
                  value={recipient.address}
                  onChange={e => updateRecipient(index, "address", e.target.value)}
                  className="flex-1 input input-bordered"
                />
                <input
                  type="number"
                  placeholder="Amount"
                  value={recipient.amount}
                  onChange={e => updateRecipient(index, "amount", e.target.value)}
                  className="w-32 input input-bordered"
                />
                {recipients.length > 1 && (
                  <button type="button" onClick={() => removeRecipient(index)} className="btn btn-error btn-square">
                    <TrashIcon className="w-4 h-4" />
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>

        <button type="button" onClick={addRecipient} className="btn btn-ghost btn-sm">
          <PlusIcon className="w-4 h-4" />
          Add Recipient
        </button>

        {/* Summary */}
        <div className="mt-4 stats bg-base-200/[40%]">
          <div className="stat">
            <div className="stat-title">Total Amount</div>
            <div className="text-lg stat-value">
              {formatEther(getTotalAmount())} {tokenSymbol || ""}
            </div>
          </div>
        </div>

        {/* Send Button */}
        <div className="justify-end mt-4 card-actions">
          <button onClick={sendBatch} disabled={!address || !isValid || isLoading} className="btn btn-primary">
            {isLoading ? (
              <>
                <span className="loading loading-spinner"></span>
                Sending...
              </>
            ) : (
              "Send Batch"
            )}
          </button>
        </div>
      </div>
    </div>
  );
};

export default MultiSender;