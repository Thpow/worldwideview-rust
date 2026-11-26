# National Hydrography Dataset Plus High Resolution — Sinks

WorldWideView Rust data-source package for `arcgis.21b3bad712c8.l2`.

ArcGIS FeatureServer layer 'Sinks' from 'National Hydrography Dataset Plus High Resolution'. Lakes, ponds, streams, rivers, wetlands, and other hydrologic features of the United States from the National Hydrography Database Plus - High Resolution Release 2 (February 2025).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21b3bad712c84cae82830569ce53326f
- Service: https://services5.arcgis.com/7weheFjxuNkGGiZi/arcgis/rest/services/National_Hydrography_Dataset_Plus_High_Resolution/FeatureServer
- Layer: `Sinks` (`esriGeometryPoint`)
- Owner: `esri_environments`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
