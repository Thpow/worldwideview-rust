# Public Wastewater — Manhole Labels

WorldWideView Rust data-source package for `arcgis.4193e411d456.l10`.

ArcGIS FeatureServer layer 'Manhole Labels' from 'PublicWastewater'. Wastewater service for use in public facing maps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4193e411d4564e2c8e5c9e5966bb5482
- Service: https://services2.arcgis.com/9qPLjNtocjo438CJ/arcgis/rest/services/PublicWastewater/FeatureServer
- Layer: `Manhole Labels` (`esriGeometryPoint`)
- Owner: `kjcorcor@stpete.org_CSP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
