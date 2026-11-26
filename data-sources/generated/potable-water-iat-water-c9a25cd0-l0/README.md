# Potable Water — IAT Water

WorldWideView Rust data-source package for `arcgis.c9a25cd0653c.l0`.

ArcGIS FeatureServer layer 'IAT_Water' from 'Potable Water'. This layer file represents potable sources of water along or near the Ice Age Trail.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c9a25cd0653c4576955043584b5c15c8
- Service: https://services.arcgis.com/EeCmkqXss9GYEKIZ/arcgis/rest/services/IAT_Potable_Water/FeatureServer
- Layer: `IAT_Water` (`esriGeometryPoint`)
- Owner: `tstram_iat`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
