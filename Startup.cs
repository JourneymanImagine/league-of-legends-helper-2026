using System;
using System.Collections.Generic;
using System.Linq;

namespace leagueoflegendshelper2026;

public static class BuildInfo
{
    public const string Version = "utmk-8a4c26";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// d8gu-1730
