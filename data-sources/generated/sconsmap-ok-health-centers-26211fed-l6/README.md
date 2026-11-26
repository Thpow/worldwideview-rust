# sconsmap ok — Health Centers

WorldWideView Rust data-source package for `arcgis.26211fed2af5.l6`.

ArcGIS FeatureServer layer 'Health_Centers' from 'sconsmap_ok'. Map required to Calculate area as Differential GPS System,check Land titles and update data and the overview of the GIS Office. It can be accessed by the authority to have a clear view about the tea farms planted by SCON(S) Years by Years.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=26211fed2af5463295550182a68cf077
- Service: https://services9.arcgis.com/g8yz6WFPMjUDoxKn/arcgis/rest/services/sconsmap_ok/FeatureServer
- Layer: `Health_Centers` (`esriGeometryPoint`)
- Owner: `scon@twfa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
