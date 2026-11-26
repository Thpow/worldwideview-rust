# Weather Watches and Warnings and Advisory (WWA) - Feature Service (CloudGIS) — Current Warnings

WorldWideView Rust data-source package for `arcgis.3c05f4fe9858.l0`.

ArcGIS FeatureServer layer 'CurrentWarnings' from 'Weather Watches and Warnings and Advisory (WWA) - FeatureService (CloudGIS)'. Current watch, warnings, and advisory polygons issued by the National Weather Service (FeatureService)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c05f4fe98584db18033c208c2b60a5e
- Service: https://mapservices.weather.noaa.gov/eventdriven/rest/services/WWA/watch_warn_adv/FeatureServer
- Layer: `CurrentWarnings` (`esriGeometryPolygon`)
- Owner: `NWS.IDP.GIS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
