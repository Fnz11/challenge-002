"use client";

import type { NextPage } from "next";
import MultiSender from "~~/components/MultiSender";

const Home: NextPage = () => {
  return (
    <>
      <div className="flex items-center justify-center min-h-screen p-4">
        <div className="w-full max-w-2xl">
          <div className="mb-8 text-center">
            <h1 className="mb-2 text-3xl font-bold">Challenge 002 - Multi Token Sender</h1>
            <p className="text-base-content/60">Send tokens to multiple recipients in one transaction</p>
          </div>
          <MultiSender />
        </div>
      </div>
    </>
  );
};

export default Home;
