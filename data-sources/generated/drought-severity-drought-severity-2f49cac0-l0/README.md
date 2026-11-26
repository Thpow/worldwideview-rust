# Drought Severity

WorldWideView Rust data-source package for `arcgis.2f49cac0264b.l0`.

ArcGIS FeatureServer layer 'Drought Severity' from 'Drought Severity'. Drought severity estimates the average of the length times the dryness of droughts from 1901 to 2008. Drought is defined as a continuous period where soil...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f49cac0264b47ba896f850424351653
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Drought_Severity/FeatureServer
- Layer: `Drought Severity` (`esriGeometryPolygon`)
- Owner: `abuckley_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
