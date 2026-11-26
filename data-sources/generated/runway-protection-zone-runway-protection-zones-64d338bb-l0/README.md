# Runway Protection Zone — Runway Protection Zones

WorldWideView Rust data-source package for `arcgis.64d338bb4700.l0`.

ArcGIS FeatureServer layer 'Runway Protection Zones' from 'Runway Protection Zone'. According to city ordinance, there are no existing flight obstructions such as towers, chimneys or other tall structures, or natural obstructions outside the proposed airport which would fall within the approach zone to any of the proposed runways or landing strips of the airport.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64d338bb470042e9ba5aff475ed28014
- Service: https://services1.arcgis.com/XxHmL09eFqJWI0gE/arcgis/rest/services/Runway_Protection_Zone/FeatureServer
- Layer: `Runway Protection Zones` (`esriGeometryPolygon`)
- Owner: `BismarckGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
