/* "How to play" for the board games. Keep in step with the server rules in src/multiplayer. */
const BQHowTo = (() => {
  const rules = {
    chess: ["White moves first. Select a piece, then select a marked square.",
      "Castling, en passant and pawn promotion are all allowed.",
      "Win by checkmate: attack the king so that it cannot escape.",
      "It is a draw on stalemate, a threefold repeat, 50 moves each without a capture or pawn move, or too few pieces to mate."],
    ludo: ["Select the die to roll. You need a 6 to bring a token out.",
      "Select a token to move it by the number rolled.",
      "A 6, a capture or a token reaching home gives you another turn. Three 6s in a row lose the turn.",
      "Land on a rival token to send it back. Tokens on start and star squares are safe.",
      "You need the exact number to reach home. First to bring all four tokens home wins."],
    checkers: ["Red moves first. Pieces move one square diagonally forward.",
      "Jump over a rival piece to capture it. If you can capture, you must.",
      "Keep jumping with the same piece while it can capture.",
      "A piece that reaches the far end becomes a king and can move backward too. Being crowned ends the turn.",
      "Win when your rival has no move. 40 moves each with only kings moving and no capture is a draw."],
    reversi: ["Black moves first.",
      "Place a disc so that rival discs are trapped in a line between it and another of yours. They flip to your colour.",
      "Every move must flip at least one disc. A player with no move is skipped.",
      "When neither player can move, the most discs wins."],
    dots: ["Take turns drawing one line between two dots.",
      "Draw the fourth side of a box to claim it, then draw again.",
      "When every box is claimed, the most boxes wins."],
    gomoku: ["Black moves first. Take turns placing a stone on any empty point.",
      "Win by getting five or more stones in a row: across, down or diagonally.",
      "If the board fills up first, it is a draw."],
    four: ["Take turns dropping a disc into a column. It falls to the lowest free space.",
      "Win by getting four in a row: across, down or diagonally.",
      "If the board fills up first, it is a draw."],
    tictactoe: ["X moves first. Take turns marking an empty square.",
      "Win by getting three in a row: across, down or diagonally.",
      "If all nine squares fill up first, it is a draw."],
  };
  /* Fills a .how-to box with the steps for one game. */
  return (box, game) => {
    box.querySelector(".how-steps").replaceChildren(...(rules[game] ?? []).map((text) => Object.assign(document.createElement("li"), { textContent: text })));
  };
})();
