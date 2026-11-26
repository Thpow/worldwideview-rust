# Nebraska HUC12 Basins

WorldWideView Rust data-source package for `arcgis.d5acafa14438.l0`.

ArcGIS FeatureServer layer 'Nebraska_HUC12_Basins' from 'Nebraska HUC12 Basins'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5acafa1443843b2a67e649bd5156954
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Nebraska_HUC12_Basins/FeatureServer
- Layer: `Nebraska_HUC12_Basins` (`esriGeometryPolygon`)
- Owner: `NWS.CYS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
