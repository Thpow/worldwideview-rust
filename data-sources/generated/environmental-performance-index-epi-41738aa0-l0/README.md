# Environmental Performance Index — EPI

WorldWideView Rust data-source package for `arcgis.41738aa0a427.l0`.

ArcGIS FeatureServer layer 'EPI' from 'Environmental Performance Index'. The 2020 Environmental Performance Index, a scorecard ranking 180 countries on how well they are managing natural resources, pursuing sustainability, and protecting public health.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41738aa0a4274f16ae483d1da8897334
- Service: https://services1.arcgis.com/7uJv7I3kgh2y7Pe0/arcgis/rest/services/Environmental_Performance_Index_(View)/FeatureServer
- Layer: `EPI` (`esriGeometryPolygon`)
- Owner: `epi@yale`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
