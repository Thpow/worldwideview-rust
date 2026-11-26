# COVID Vacicne Sites — BCCOVID19 VacSites

WorldWideView Rust data-source package for `arcgis.5e5b853d3f44.l0`.

ArcGIS FeatureServer layer 'BCCOVID19_VacSites' from 'COVID_VacicneSites_gdb'. This layer contains the stationary COVID19 vaccination sites for Burlington County, NJ as off 6/28/2021

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e5b853d3f4442bc91546892d158cfe0
- Service: https://services1.arcgis.com/X3dmaNvzWUnemDAc/arcgis/rest/services/COVID_VacicneSites_gdb/FeatureServer
- Layer: `BCCOVID19_VacSites` (`esriGeometryPoint`)
- Owner: `merrilee`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
