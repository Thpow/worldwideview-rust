# NCDOT Traffic Signals Public View — NCDOT Traffic Signals

WorldWideView Rust data-source package for `arcgis.7e9cb03910af.l0`.

ArcGIS FeatureServer layer 'NCDOT_Traffic_Signals' from 'NCDOT Traffic Signals Public View'. Please sign in to ArcGIS Online for the Export Data button to appear. Included within is a projection of NCDOT owned signals and flashers throughout the state of North Carolina. Not included within are signals that are currently owned by local municipalities or governments. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7e9cb03910af4d4a9626dda5dd9af862
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/NCDOT_Traffic_Signals_Public_View/FeatureServer
- Layer: `NCDOT_Traffic_Signals` (`esriGeometryPoint`)
- Owner: `Signals.TSMO.NCDOT.GOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
