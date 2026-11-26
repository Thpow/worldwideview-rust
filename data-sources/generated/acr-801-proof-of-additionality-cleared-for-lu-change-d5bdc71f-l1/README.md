# ACR 801 Proof of Additionality — Cleared for LU change

WorldWideView Rust data-source package for `arcgis.d5bdc71f48ab.l1`.

ArcGIS FeatureServer layer 'Cleared_for_LU_change' from 'ACR 801 Proof of Additionality'. This layer is derived from scanning Google Earth Pro historical satellite images to identify points of permanent land use change over time and sites of clearcuts through time. Land use changes include locations where forested areas were cleared for: housing, agriculture (poultry barns, pasture land, crop fields), and industrial uses (quarries, fact

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5bdc71f48ab412190c3c369d16cbb46
- Service: https://services.arcgis.com/Zxw8gI8UkHX9cIwx/arcgis/rest/services/ACR_801_Proof_of_Additionality/FeatureServer
- Layer: `Cleared_for_LU_change` (`esriGeometryPoint`)
- Owner: `tfranks2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
