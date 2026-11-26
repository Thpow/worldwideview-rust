# Misc Construction — EMAP CN UTC V

WorldWideView Rust data-source package for `arcgis.c6a50e9358d8.l0`.

ArcGIS FeatureServer layer 'EMAP_CN_UTC_V' from 'Misc Construction'. Features representing Roads Construction division projects for the current calendar year for various Contracted Services projects. These represent projects for Spray Patching, Crack Sealing, Miscellaneous Asphalt Tier 2 Reconstruction, Railway Crossing Upgrades and Road Maintenance upgrade projects. Their purpose is to allow coordination of work be

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c6a50e9358d84bfb912effaf1918df68
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Misc_Construction/FeatureServer
- Layer: `EMAP_CN_UTC_V` (`esriGeometryPolyline`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
