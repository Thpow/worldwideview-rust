# Met Eireann all stations — tucson

WorldWideView Rust data-source package for `arcgis.a50af3603fa9.l0`.

ArcGIS FeatureServer layer 'tucson' from 'Met Eireann all stations_WFL1'. Met Eireann stations Automatic: Airport (aviation), Tucson (automatic weather stations), CAMP (automatic climate stations) Manual: climate and rainfall Buoys (M)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a50af3603fa9465bb41429000589497f
- Service: https://services.arcgis.com/JXsyb7NgEBa6bFlr/arcgis/rest/services/Met_Eireann_all_stations_WFL1/FeatureServer
- Layer: `tucson` (`esriGeometryPoint`)
- Owner: `Ancasilvia.Turcu.2021_NUIM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
