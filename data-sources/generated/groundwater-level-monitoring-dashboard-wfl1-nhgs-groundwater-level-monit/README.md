# Groundwater Level Monitoring Dashboard — NHGS Groundwater Level Monitoring Wells

WorldWideView Rust data-source package for `arcgis.93435a3ffa01.l0`.

ArcGIS FeatureServer layer 'NHGS Groundwater Level Monitoring Wells' from 'Groundwater Level Monitoring _ Dashboard_WFL1'. Most recent statistical status of groundwater level monitoring wells in New Hampshire monitored by NHGS. Status is relative to statistical envelopes calculated over each well’s period of record.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=93435a3ffa0142c693ffe243e5d7c48e
- Service: https://services1.arcgis.com/MAcUimSes4gPY4sM/arcgis/rest/services/Groundwater_Level_Monitoring___Dashboard_WFL1/FeatureServer
- Layer: `NHGS Groundwater Level Monitoring Wells` (`esriGeometryPoint`)
- Owner: `mike.howley_NHDES`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
