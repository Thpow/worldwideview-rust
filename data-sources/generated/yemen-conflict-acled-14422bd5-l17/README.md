# Yemen Conflict — ACLED

WorldWideView Rust data-source package for `arcgis.14422bd5fa26.l17`.

ArcGIS FeatureServer layer 'ACLED' from 'Yemen Conflict'. Layers cataloging violence in Yemen from 2018 to the present, and regions of varying authority in November 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=14422bd5fa26478d93289062ccb4644d
- Service: https://services1.arcgis.com/BkEmXKuPzvnbC7ZB/arcgis/rest/services/Yemen_Conflict/FeatureServer
- Layer: `ACLED` (`esriGeometryPoint`)
- Owner: `nyates1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
