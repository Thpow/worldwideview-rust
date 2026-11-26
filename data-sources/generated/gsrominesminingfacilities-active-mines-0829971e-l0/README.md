# GSRO Mines Mining Facilities — Active Mines

WorldWideView Rust data-source package for `arcgis.0829971e3959.l0`.

ArcGIS FeatureServer layer 'Active Mines' from 'GSROMinesMiningFacilities'. GSRO - location of active and disused (post 1950) mines; historic State Mining Facilities and current State Mining Facilities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0829971e395949588314f90b468f1514
- Service: https://services2.arcgis.com/9g6TNz2FCkMRX6Tw/arcgis/rest/services/GSROMinesMiningFacilities/FeatureServer
- Layer: `Active Mines` (`esriGeometryPoint`)
- Owner: `PADOonagh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
