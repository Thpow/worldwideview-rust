# Fish Advisory — Fish Consumption Advisory

WorldWideView Rust data-source package for `arcgis.3b59fc8f9dad.l0`.

ArcGIS FeatureServer layer 'Fish Consumption Advisory' from 'Fish Advisory'. This dataset shows the locations of fish consumption advisories. ADEQ monitors contaminants in fish tissues and issues advisories when contaminant levels are higher than health standards. Owned by the Surface Water Quality Improvement section, this dataset is updated as needed and is for general reference only in My Community.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b59fc8f9dad42348769f719d8bf1f56
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/Fish_Advisory/FeatureServer
- Layer: `Fish Consumption Advisory` (`esriGeometryPoint`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
