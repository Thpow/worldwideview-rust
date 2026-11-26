# CoastalRegulatoryLine: CoastalRegulatoryLine

WorldWideView Rust data-source package for `arcgis.c90b89b1ea05.l0`.

ArcGIS FeatureServer layer 'CoastalRegulatoryLine' from 'CoastalRegulatoryLine'. The CoastalRegulatoryLine layer includes a Gulf Beach Setback line, a Barrier Island Twenty-Year Hazard line and a Coastal Construction Setback line.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c90b89b1ea05426a8a734d7cb79132ec
- Service: https://ags3.scgov.net/server/rest/services/Hosted/CoastalRegulatoryLine/FeatureServer
- Layer: `CoastalRegulatoryLine` (`esriGeometryPolyline`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
