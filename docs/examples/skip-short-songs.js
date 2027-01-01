// @name Skip short songs
// @description Goes on to the next song when one is shorter than you like.
// @icon SkipForward
// @category Playback
// @permission none
// @version 1.0

Nixtify.settings.define([
    { id: "seconds", type: "number", label: "Shortest song, in seconds", min: 10, max: 180, step: 10, default: 60 },
]);

Nixtify.Player.addEventListener("songchange", () => {
    const song = Nixtify.Player.data?.item;
    const length = Nixtify.Player.getDuration();
    if (!song || !length || length >= Nixtify.settings.get("seconds") * 1000) return;
    Nixtify.Player.next();
    Nixtify.showNotification(`Skipped ${song.name}`);
});
