# LLPG Features vw — Allotments

WorldWideView Rust data-source package for `arcgis.d4140819c414.l0`.

ArcGIS FeatureServer layer 'Allotments' from 'LLPG_Features_vw'. Local Land and Property Gazetteer (LLPG) Classifications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d4140819c4144ced87fec5c603a6913f
- Service: https://services8.arcgis.com/FOeNsIAoVWzxh1TN/arcgis/rest/services/LLPG_Features_vw/FeatureServer
- Layer: `Allotments` (`esriGeometryPoint`)
- Owner: `jbarwell@copeland.gov.uk_copelandbc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
