# IDA Proposed Existing — Proposed Improvements mask

WorldWideView Rust data-source package for `arcgis.6ff15a0a4188.l7`.

ArcGIS FeatureServer layer 'ProposedImprovements_mask' from 'IDA_Proposed_Existing_WFL1'. 240045

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ff15a0a41884c5bac0deb4ad7728653
- Service: https://services8.arcgis.com/CId9zss9qRBKDjB0/arcgis/rest/services/IDA_Proposed_Existing_WFL1/FeatureServer
- Layer: `ProposedImprovements_mask` (`esriGeometryPolyline`)
- Owner: `scalabrese_ardurra`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
