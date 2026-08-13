import request from "@/services/request";

export async function getSaying(signal) {
  const { data } = await request.get("https://uapis.cn/api/v1/saying", {
    signal,
  });

  return typeof data?.text === "string" ? data.text.trim() : "";
}
