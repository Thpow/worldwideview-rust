# Acsaja — ACSA Jurisdictional Areas

WorldWideView Rust data-source package for `arcgis.39d2682e8efd.l0`.

ArcGIS FeatureServer layer 'ACSA Jurisdictional Areas' from 'ACSAJA'. Albemarle County Service Authority jurisdictional areas (ACSAJA) indicating areas eligible for public water and/or sewer service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39d2682e8efd49ee9b23d1ab96924f2f
- Service: https://services2.arcgis.com/khVz7mitcPJHUnlM/arcgis/rest/services/acsaja/FeatureServer
- Layer: `ACSA Jurisdictional Areas` (`esriGeometryPolygon`)
- Owner: `AGOL_Data_Publisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
