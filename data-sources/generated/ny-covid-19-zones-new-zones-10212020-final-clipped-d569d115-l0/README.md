# NY COVID-19 Zones: new_zones_10212020_final_clipped

WorldWideView Rust data-source package for `arcgis.d569d1157f4c.l0`.

ArcGIS FeatureServer layer 'new_zones_10212020_final_clipped' from 'NY COVID-19 Zones'. The following layer shows hotspot areas as delineated by NY State government. The layer shows red, orange, and yellow zones and provides activity guidance via attributes. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d569d1157f4c49e482cfcc5a00ff6dae
- Service: https://services1.arcgis.com/oOUgp466Coyjcu6V/arcgis/rest/services/HotSpots_Union_Dissolve/FeatureServer
- Layer: `new_zones_10212020_final_clipped` (`esriGeometryPolygon`)
- Owner: `pkunduNYC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
