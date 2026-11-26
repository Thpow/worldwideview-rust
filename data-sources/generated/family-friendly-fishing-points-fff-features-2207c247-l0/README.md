# Family Friendly Fishing Points — fff features

WorldWideView Rust data-source package for `arcgis.2207c2473c1b.l0`.

ArcGIS FeatureServer layer 'fff_features' from 'Family Friendly Fishing Points'. Fishing spots in Michigan that are easy to access, have a high likelihood of catching fish and are family-friendly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2207c2473c1b4bd0ab9f553480a1c0cf
- Service: https://services3.arcgis.com/Jdnp1TjADvSDxMAX/arcgis/rest/services/family_friendly_fishing_readonly/FeatureServer
- Layer: `fff_features` (`esriGeometryPoint`)
- Owner: `RubleyM1_dnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
