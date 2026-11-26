# IL_Counties_Census: IL_Counties_Census

WorldWideView Rust data-source package for `arcgis.38c4401079c5.l0`.

ArcGIS FeatureServer layer 'IL_Counties_Census' from 'IL_Counties_Census'. tl_2020_17_county20.zip Illinois county boundaries downloaded from the Census.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38c4401079c54867a67591c314106b32
- Service: https://services3.arcgis.com/nFFcPPLKoorzscR5/arcgis/rest/services/IL_Counties_Census/FeatureServer
- Layer: `IL_Counties_Census` (`esriGeometryPolygon`)
- Owner: `BDavis@elections.il.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
