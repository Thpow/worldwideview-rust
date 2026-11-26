# USA PM 2.5 Hot Spots by 50km Hex Bins — Hex Bin 50km

WorldWideView Rust data-source package for `arcgis.3a9b4a704b6e.l3`.

ArcGIS FeatureServer layer 'Hex Bin 50km' from 'USA PM 2.5 Hot Spots by 50km Hex Bins'. This layer shows the statistical hot spots of PM 2.5 in the US by 50km hex bins 1998-2016. The data is created from NASA SEDAC data and aggregated to the hex bins and run through a multidimensional space time cube analysis and emerging hot spot.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a9b4a704b6e446aa1ae1642e0c038b7
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/USA_PM25_HexBins/FeatureServer
- Layer: `Hex Bin 50km` (`esriGeometryPolygon`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
