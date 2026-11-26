# 20155 Washougal SMAP Web Layers — Hot Spots

WorldWideView Rust data-source package for `arcgis.dec990762a41.l13`.

ArcGIS FeatureServer layer 'Hot Spots' from '20155 Washougal SMAP Web Layers'. These web layers will feed into the Web Map and any Web Apps that will be created for collaboration between the City of Washougal and Otak. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dec990762a414901abdcce166d87adc4
- Service: https://services2.arcgis.com/yhIfgvwxY3mhZjvt/arcgis/rest/services/20155_Washougal_SMAP_Web_Layers/FeatureServer
- Layer: `Hot Spots` (`esriGeometryPoint`)
- Owner: `Trista.Kobluskie_Otak`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
