# Channels, Basins, and Anchorages

WorldWideView Rust data-source package for `arcgis.6b4c8b0fe9cc.l0`.

ArcGIS FeatureServer layer 'Channels, Basins, and Anchorages' from 'Channels, Basins, and Anchorages'. Channels, Basins, and Anchorages is 1:20,000-scale data. It depicts the location of federal and non-federal channels, basins, and anchorages areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b4c8b0fe9cc4912b0c230ae67336d20
- Service: https://services1.arcgis.com/FjPcSmEFuDYlIdKC/arcgis/rest/services/Chanels_Basins_and_Anchorages/FeatureServer
- Layer: `Channels, Basins, and Anchorages` (`esriGeometryPolygon`)
- Owner: `deepgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
