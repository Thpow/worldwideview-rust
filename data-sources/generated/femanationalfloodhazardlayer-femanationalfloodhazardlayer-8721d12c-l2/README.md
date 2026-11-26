# FEMA National Flood Hazard Layer

WorldWideView Rust data-source package for `arcgis.8721d12cac36.l2`.

ArcGIS FeatureServer layer 'FEMANationalFloodHazardLayer' from 'FEMANationalFloodHazardLayer'. The FIRM is the basis for floodplain management, mitigation, and insurance activities for the National Flood Insurance Program (NFIP). Insurance applications include enforcement of the mandatory purchase requirement of the Flood Disaster Protection Act, which "... requires the purchase of flood insurance by property owners who are being assisted by

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8721d12cac3642d09c5a43475ca142e2
- Service: https://services8.arcgis.com/e79da2LBxIrnj0jp/arcgis/rest/services/FEMANationalFloodHazardLayer/FeatureServer
- Layer: `FEMANationalFloodHazardLayer` (`esriGeometryPolygon`)
- Owner: `WestwoodGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
