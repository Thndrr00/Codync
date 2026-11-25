package com.codync.android.core

import java.net.URI
import java.net.URLDecoder
import java.nio.charset.StandardCharsets

/** A widget's or a notification's artifact link, with the account and computer that made it. */
data class ArtifactDestination(val scope: String, val computerId: String, val artifactId: String) {
    companion object {
        fun parse(value: String, scheme: String): ArtifactDestination {
            val uri = URI(value)
            require(uri.scheme == scheme && uri.rawAuthority == "artifact" && uri.fragment == null)
            val path = uri.path
            require(path.startsWith('/') && path.count { it == '/' } == 1)
            val artifact = path.drop(1).lowercase()
            require(artifact.length == 36 && artifact.none(Char::isISOControl))
            val query = uri.rawQuery.orEmpty().split('&').filter(String::isNotEmpty).map { item ->
                val pair = item.split('=', limit = 2)
                require(pair.size == 2)
                URLDecoder.decode(pair[0], StandardCharsets.UTF_8.name()) to URLDecoder.decode(pair[1], StandardCharsets.UTF_8.name())
            }
            require(query.count { it.first == "scope" } == 1 && query.count { it.first == "computer" } == 1)
            val scope = query.single { it.first == "scope" }.second
            val computer = query.single { it.first == "computer" }.second
            require(scope == "local" || scope.matches(Regex("[a-f0-9]{64}")))
            require(computer.matches(Regex("[A-Za-z0-9_-]{22}")))
            computer.decodeBase64Url(16)
            return ArtifactDestination(scope, computer, artifact)
        }
    }
}
