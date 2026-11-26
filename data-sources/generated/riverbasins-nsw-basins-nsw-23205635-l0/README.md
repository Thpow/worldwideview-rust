# RiverBasins NSW

WorldWideView Rust data-source package for `arcgis.2320563598d5.l0`.

ArcGIS FeatureServer layer 'Basins_NSW' from 'RiverBasins_NSW'. NSW Australia River Basins 1997. Commonwealth of Australia (Geoscience Australia). Shows the boundaries of the Australian basins as defined by the Agriculture and Resource Management Council of Australia and New Zealand (ARMCANZ).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2320563598d54d6eb3450d56e9870697
- Service: https://services1.arcgis.com/ote4BhoDTJeZCJbh/arcgis/rest/services/RiverBasins_NSW/FeatureServer
- Layer: `Basins_NSW` (`esriGeometryPolygon`)
- Owner: `nswses.gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
