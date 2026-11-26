# JCOS Final Project Areas — JCOS Project Areas

WorldWideView Rust data-source package for `arcgis.e4df88c530da.l0`.

ArcGIS FeatureServer layer 'JCOS_ProjectAreas' from 'JCOS_Final_ProjectAreas'. Drone flight areas used for invasive species classification 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e4df88c530da4c1dacfab7cbe5b682d6
- Service: https://services.arcgis.com/pgpW6qJ4VMq85bSI/arcgis/rest/services/JCOS_Final_ProjectAreas/FeatureServer
- Layer: `JCOS_ProjectAreas` (`esriGeometryPolygon`)
- Owner: `MatrixGeneral`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
