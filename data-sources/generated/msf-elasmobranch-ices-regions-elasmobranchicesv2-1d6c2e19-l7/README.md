# MSF Elasmobranch ICES Regions — elasmobranch ICE Sv2

WorldWideView Rust data-source package for `arcgis.1d6c2e19337c.l7`.

ArcGIS FeatureServer layer 'elasmobranchICESv2' from 'MSF_Elasmobranch_ICES_Regions'. International Council Exploration of the Sea (ICES) Statistical Sub Rectangle units reporting elasmobranchs caught by anglers and charter boat skippers and tagged on behalf of Inland Fisheries Ireland (formerly Irish Fisheries Trust and the Central Fisheries Board), grouped by decade.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d6c2e19337c40dfa45e7ecb88ed359c
- Service: https://services-eu1.arcgis.com/tnPmSZbB6GEKJjh8/arcgis/rest/services/MSF_Elasmobranch_ICES_Regions/FeatureServer
- Layer: `elasmobranchICESv2` (`esriGeometryPolygon`)
- Owner: `InlandFisheriesIreland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
