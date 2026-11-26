# 2022 Voting Districts — Voting Sites

WorldWideView Rust data-source package for `arcgis.71fb0970d0d2.l24`.

ArcGIS FeatureServer layer 'Voting Sites' from '2022 Voting Districts'. Washington County Voting Districts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71fb0970d0d24d1c8ef1b93696b0465e
- Service: https://services.arcgis.com/91hXl6NfvLGEi8x5/arcgis/rest/services/2022_Voting_Districts/FeatureServer
- Layer: `Voting Sites` (`esriGeometryPoint`)
- Owner: `Idaho_State_Tax_Comm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
