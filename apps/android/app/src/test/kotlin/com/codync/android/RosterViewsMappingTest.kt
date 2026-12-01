package com.codync.android

import com.codync.android.core.RosterViewFilter
import com.codync.android.core.RosterViewsAnswer
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Test

class RosterViewsMappingTest {
    @Test fun attentionAndPinnedMapBothWays() {
        assertEquals(RosterFilter.NeedsInput, RosterViewFilter.Attention.toRosterFilter())
        assertEquals(RosterViewFilter.Attention, RosterFilter.NeedsInput.toViewFilter())
        assertEquals(RosterFilter.Pinned, RosterViewFilter.Pinned.toRosterFilter())
        assertEquals(RosterViewFilter.Pinned, RosterFilter.Pinned.toViewFilter())
    }

    @Test fun groupsAreSavedAsAllAndEveryComputerDecodesAsNoComputer() {
        assertEquals(RosterViewFilter.All, RosterFilter.Groups.toViewFilter())
        val answer = Json { ignoreUnknownKeys = true }.decodeFromString<RosterViewsAnswer>(
            """{"views":[{"id":"v1","name":"Mine","filter":"pinned","computerId":null,"count":1}]}"""
        )
        assertEquals(RosterViewFilter.Pinned, answer.views.single().filter)
        assertEquals(null, answer.views.single().computerId)
    }
}
