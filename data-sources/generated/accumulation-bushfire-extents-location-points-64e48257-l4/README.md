# Accumulation Bushfire Extents — Location Points

WorldWideView Rust data-source package for `arcgis.64e482578062.l4`.

ArcGIS FeatureServer layer 'Location Points' from 'Accumulation Bushfire Extents'. 3-hourly snapshots of bushfire and prescribed burn extents

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64e4825780624e9abdd42e1d49afd27a
- Service: https://services-ap1.arcgis.com/ypkPEy1AmwPKGNNv/arcgis/rest/services/3-Hourly_Bushfire_Accumulation_2_view/FeatureServer
- Layer: `Location Points` (`esriGeometryPoint`)
- Owner: `aus_digitalatlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
