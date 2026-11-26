# Falii

WorldWideView Rust data-source package for `arcgis.5b861dc25fa0.l0`.

ArcGIS FeatureServer layer 'Falii' from 'Falii'. Reference: Dinu C., Raileanu V. and project members (2008) Map with the main fault systems in Romania. Project CEEX no. 647/2005

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b861dc25fa048f1bc99526ccb3511c3
- Service: https://services8.arcgis.com/SXiEEy1skwB5SrYh/arcgis/rest/services/Falii/FeatureServer
- Layer: `Falii` (`esriGeometryPolyline`)
- Owner: `dragos.toma`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
