# StreamOrder Wshed USGSite — USGS FortCollins

WorldWideView Rust data-source package for `arcgis.ea2c60cdb64a.l0`.

ArcGIS FeatureServer layer 'USGS_FortCollins' from 'StreamOrder_Wshed_USGSite'. StreamOrder, Watershed, and USGS Site location of Fort Collins. For use in Poudre Canyon Flash Flood study

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea2c60cdb64a4d7c907463f50543fab9
- Service: https://services.arcgis.com/gfpXnknjcY6QHKhU/arcgis/rest/services/StreamOrder_Wshed_USGSite/FeatureServer
- Layer: `USGS_FortCollins` (`esriGeometryPoint`)
- Owner: `kast_deagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
