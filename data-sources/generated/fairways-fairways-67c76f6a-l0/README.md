# Fairways

WorldWideView Rust data-source package for `arcgis.67c76f6aba9c.l0`.

ArcGIS FeatureServer layer 'Fairways' from 'Fairways'. This dataset represents shipping fairways within the Gulf of Mexico used to support coastal and ocean planning and other activities pursuant to various maritime and environmental laws and acts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67c76f6aba9c48f2a9071298ab323613
- Service: https://services5.arcgis.com/g7OtfotLzNoMMSUp/arcgis/rest/services/Fairways/FeatureServer
- Layer: `Fairways` (`esriGeometryPolygon`)
- Owner: `mcbridej@mms.gov_BOBSON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
