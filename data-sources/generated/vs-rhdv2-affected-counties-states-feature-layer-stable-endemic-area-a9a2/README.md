# VS RHDV2 Affected Counties States — Stable Endemic Area

WorldWideView Rust data-source package for `arcgis.a9a2b201ea07.l0`.

ArcGIS FeatureServer layer 'Stable_Endemic_Area' from 'VS RHDV2 Affected Counties States Feature Layer'. Rabbit Hemorrhagic Disease Virus 2 (RHDV2) affected counties and states and the Stable/Endemic area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a9a2b201ea0743f0915b6daede2ec7c5
- Service: https://services7.arcgis.com/2C1NQ7u6M6SXoa8p/arcgis/rest/services/RHDV2_Affected_Counties_States/FeatureServer
- Layer: `Stable_Endemic_Area` (`esriGeometryPolygon`)
- Owner: `28142016052006037810233_usda_mrp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
