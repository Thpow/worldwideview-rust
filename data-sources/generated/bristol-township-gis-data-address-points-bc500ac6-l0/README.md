# Bristol Township GIS Data — Address Points

WorldWideView Rust data-source package for `arcgis.bc500ac60816.l0`.

ArcGIS FeatureServer layer 'Address_Points' from 'Bristol Township GIS Data'. Layers for Bristol Township.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc500ac608164e12baac29db65b154da
- Service: https://services3.arcgis.com/SP47Tddf7RK32lBU/arcgis/rest/services/Bristol_Township_GIS_Data/FeatureServer
- Layer: `Address_Points` (`esriGeometryPoint`)
- Owner: `BucksCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
