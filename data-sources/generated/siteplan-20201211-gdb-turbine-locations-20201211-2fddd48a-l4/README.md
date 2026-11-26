# SitePlan 20201211 — Turbine Locations 20201211

WorldWideView Rust data-source package for `arcgis.2fddd48ac96b.l4`.

ArcGIS FeatureServer layer 'Turbine_Locations_20201211' from 'SitePlan_20201211_gdb'. This feature service contains layers describing planned infrastructure details for the Rocky Forge Wind Farm project in Botetourt County, VA. This data is associated with Apex Clean Energy. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2fddd48ac96b41d393c896d67a0da03d
- Service: https://services6.arcgis.com/cGI8zn9Oo7U9dF6z/arcgis/rest/services/SitePlan_20201211_gdb/FeatureServer
- Layer: `Turbine_Locations_20201211` (`esriGeometryPoint`)
- Owner: `DPMC_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
