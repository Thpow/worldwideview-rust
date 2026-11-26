# Manawatu Active Folds

WorldWideView Rust data-source package for `arcgis.db8bfce7b04d.l0`.

ArcGIS FeatureServer layer 'Manawatu_Active_Folds' from 'Manawatu Active Folds'. The location of active surface folds mapped as part of a project to define Fault Avoidance Zones in Manawatu District. Created by GNS Science using LiDAR data and a regional Digital Surface Model provided by Horizons Regional Council, and from data extracted from the current Geological Map of New Zealand 1:250,000 (Heron 2018).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db8bfce7b04d4883af231c9dbb3cb6e9
- Service: https://services9.arcgis.com/CzWZ8m5FuciqBibe/arcgis/rest/services/Manawatu_Active_Folds/FeatureServer
- Layer: `Manawatu_Active_Folds` (`esriGeometryPolyline`)
- Owner: `EOC_ManawatuDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
