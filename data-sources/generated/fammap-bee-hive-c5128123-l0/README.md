# FamMap — Bee hive

WorldWideView Rust data-source package for `arcgis.c51281238f58.l0`.

ArcGIS FeatureServer layer 'Bee hive' from 'FamMap'. Features on the map are presented including the bee hives, swale, water spickets, cell tower, compost, HUB ponds, roads, trees, gates, buildings, woodlot, pasture, solar arrays, the pond, and planting fields.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c51281238f584faeaf4f0e0a93617b37
- Service: https://services1.arcgis.com/JIWIlu2r6MMHV3IP/arcgis/rest/services/FamMap/FeatureServer
- Layer: `Bee hive` (`esriGeometryPoint`)
- Owner: `gis_working_group_DickinsonGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
