# Sierra Nevada Snow and Ice Climbs — Peaks

WorldWideView Rust data-source package for `arcgis.f17763b9bcf9.l0`.

ArcGIS FeatureServer layer 'Peaks' from 'Sierra Nevada Snow and Ice Climbs'. Peaks and Alpine ice climbing routes in the Sierra Nevada of California.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f17763b9bcf94e9fad2e3940fc6f7bd0
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Sierra_Nevada_snow_and_ice_climbs/FeatureServer
- Layer: `Peaks` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
