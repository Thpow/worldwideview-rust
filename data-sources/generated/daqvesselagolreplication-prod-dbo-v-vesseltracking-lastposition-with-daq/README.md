# daq Vessel AGOL Replication PROD — v vesseltracking lastposition with daq

WorldWideView Rust data-source package for `arcgis.8687f48f354f.l0`.

ArcGIS FeatureServer layer 'dbo_v_vesseltracking_lastposition_with_daq' from 'daqVesselAGOLReplication_PROD'. Vessel positoins and tracking for ongoing surveys.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8687f48f354f4cc68056f1c2fdefa896
- Service: https://services-eu1.arcgis.com/RPib7qXCWNRDsyk1/arcgis/rest/services/daqVesselAGOLReplication_PROD/FeatureServer
- Layer: `dbo_v_vesseltracking_lastposition_with_daq` (`esriGeometryPoint`)
- Owner: `app.prod-NPD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
