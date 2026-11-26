# Stormwater — Discharge

WorldWideView Rust data-source package for `arcgis.7af3d18dc312.l0`.

ArcGIS FeatureServer layer 'Discharge' from 'Stormwater'. Stormwater service updated with AED's data. Created by Brett on 5/23/2020 and due to replace the Stormwater feature service on AGOL. MXD located at G:/Services/Stormwater.mxd. Data located at G:/Stormwater.gdb

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7af3d18dc31244bfa86d078a692882f7
- Service: https://services7.arcgis.com/HZJeRdkWfUYMPJ0A/arcgis/rest/services/Stormwater/FeatureServer
- Layer: `Discharge` (`esriGeometryPoint`)
- Owner: `GIS_Admin_TI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
