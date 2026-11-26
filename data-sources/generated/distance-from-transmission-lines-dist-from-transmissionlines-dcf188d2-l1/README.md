# Distance from Transmission Lines — Dist from Transmission L Ines

WorldWideView Rust data-source package for `arcgis.dcf188d2198e.l14`.

ArcGIS FeatureServer layer 'Dist_from_TransmissionLInes' from 'Distance from Transmission Lines'. Feature layer displaying buffers around transmission lines in the PlanRVA Region. Locations within 3 miles of an existing transmission line are preferred for new solar projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcf188d2198e4b62b73d7340ae04be7c
- Service: https://services1.arcgis.com/7SazdyBTbp9w1Fga/arcgis/rest/services/Transmission_Line_Buffers/FeatureServer
- Layer: `Dist_from_TransmissionLInes` (`esriGeometryPolygon`)
- Owner: `nkeller_PlanRVA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
