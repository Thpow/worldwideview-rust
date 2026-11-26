# SWPP — Surface Water Protection Program Streams

WorldWideView Rust data-source package for `arcgis.871f4f55be47.l0`.

ArcGIS FeatureServer layer 'Surface Water Protection Program Streams' from 'SWPP'. DO NOT USE! This dataset contains Surface Water Protection Program lakes and streams in Arizona.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=871f4f55be4743d19993c7130f6200ab
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/SWPP/FeatureServer
- Layer: `Surface Water Protection Program Streams` (`esriGeometryPolyline`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
