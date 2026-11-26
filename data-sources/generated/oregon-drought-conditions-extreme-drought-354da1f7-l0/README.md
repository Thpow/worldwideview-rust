# Oregon Drought Conditions — Extreme Drought

WorldWideView Rust data-source package for `arcgis.354da1f7cc54.l0`.

ArcGIS FeatureServer layer 'Extreme Drought' from 'Oregon Drought Conditions '. This layer features an outline of theoretic drought conditions based on typical North American Drought Monitor categories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=354da1f7cc544b04bc5be0271360e642
- Service: https://services6.arcgis.com/HvbabY0grzgZwGW1/arcgis/rest/services/Oregon_Drought_Conditions_/FeatureServer
- Layer: `Extreme Drought` (`esriGeometryPolygon`)
- Owner: `A.Fuchs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
