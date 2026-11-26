# Weather Watches and Warnings — Current Warnings

WorldWideView Rust data-source package for `arcgis.a07ade7c81fe.l0`.

ArcGIS FeatureServer layer 'CurrentWarnings' from 'Weather Watches and Warnings'. Weather Watches and Warnings

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a07ade7c81fe4574bf9640661083b646
- Service: https://mapservices.weather.noaa.gov/eventdriven/rest/services/WWA/watch_warn_adv/FeatureServer
- Layer: `CurrentWarnings` (`esriGeometryPolygon`)
- Owner: `IDOTAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
