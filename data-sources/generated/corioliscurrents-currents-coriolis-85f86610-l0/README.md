# Coriolis Currents — Currents Coriolis

WorldWideView Rust data-source package for `arcgis.85f86610d731.l0`.

ArcGIS FeatureServer layer 'Currents_Coriolis' from 'CoriolisCurrents'. Five major gyres of ocean currents caused by the Coriolis Force

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85f86610d7314f108996531f52c5d9e6
- Service: https://services.arcgis.com/6DIQcwlPy8knb6sg/arcgis/rest/services/CoriolisCurrents/FeatureServer
- Layer: `Currents_Coriolis` (`esriGeometryPolyline`)
- Owner: `Witek`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
