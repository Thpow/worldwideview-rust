# HUC6 watersheds

WorldWideView Rust data-source package for `arcgis.381083bf98e4.l0`.

ArcGIS FeatureServer layer 'HUC6_watersheds' from 'HUC6 watersheds'. A feature layer of watersheds in the eastern United States. This map layer is associated with the Tree Atlas, a component of the Forest Ecosystem Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=381083bf98e44796b67b81b44b2caf07
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/HUC6_watersheds/FeatureServer
- Layer: `HUC6_watersheds` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
