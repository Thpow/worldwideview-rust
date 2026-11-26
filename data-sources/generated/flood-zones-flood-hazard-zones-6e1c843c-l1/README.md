# Flood Zones — Flood Hazard Zones

WorldWideView Rust data-source package for `arcgis.6e1c843c4fe1.l1`.

ArcGIS FeatureServer layer 'Flood Hazard Zones' from 'Flood_Zones'. The FIRM is the basis for floodplain management, mitigation, and insurance activities for the National Flood Insurance Program (NFIP). Insurance applications include enforcement of the mandatory purchase requirement of the Flood Disaster Protection Act, which "... requires the purchase of flood insurance by property owners who are being assisted by

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e1c843c4fe14a19b5991aaace2667a9
- Service: https://services6.arcgis.com/h1LBEEg2MI7tkz4N/arcgis/rest/services/Flood_Zones/FeatureServer
- Layer: `Flood Hazard Zones` (`esriGeometryPolygon`)
- Owner: `chadwhaley311`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
