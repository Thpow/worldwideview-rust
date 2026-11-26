# Damage Viewer: Damage Points SDE

WorldWideView Rust data-source package for `arcgis.b6b9dd55450a.l0`.

ArcGIS FeatureServer layer 'Damage Points SDE' from 'Damage Viewer'. Welcome to the National Weather Service Damage Assessment Toolkit. Data on this interface is collected during NWS Post-Event Damage Assessments.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b6b9dd55450a4f64bcafb3cd6e005a5c
- Service: https://services.dat.noaa.gov/arcgis/rest/services/nws_damageassessmenttoolkit/DamageViewer/FeatureServer
- Layer: `Damage Points SDE` (`esriGeometryPoint`)
- Owner: `nws.dat_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
