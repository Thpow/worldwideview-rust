# Rain Gages

WorldWideView Rust data-source package for `arcgis.036d0b7613a8.l0`.

ArcGIS FeatureServer layer 'Rain Gages' from 'Rain Gages'. Depicts the locations where SPU has installed permanent Rain Gage monitors. Measures rainfall depth at increments of .01 inches.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=036d0b7613a84271b49294e143183f56
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Rain_Gages/FeatureServer
- Layer: `Rain Gages` (`esriGeometryPoint`)
- Owner: `PublicUtilities_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
