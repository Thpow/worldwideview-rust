# Windfarm Sensitivity Map, England (2008) — WFSM England Dissolve

WorldWideView Rust data-source package for `arcgis.a16d942df6c7.l0`.

ArcGIS FeatureServer layer 'WFSM_England_Dissolve' from 'Windfarm Sensitivity Map, England (2008)'. This map is intended to provide advice on suitability of land for wind farm development, identifying areas of medium and high ecological sensitivty to onshore wind development.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a16d942df6c749239258bbb645871873
- Service: https://services1.arcgis.com/h1C9f6qsGKmqXsVs/arcgis/rest/services/Windfarm_Sensitivity_Map_England_2008/FeatureServer
- Layer: `WFSM_England_Dissolve` (`esriGeometryPolygon`)
- Owner: `maps_RSPB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
