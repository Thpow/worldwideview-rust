# World Earthquakes (Esri Training Svc)

WorldWideView Rust data-source package for `arcgis.1efd0f15c3a1.l2`.

ArcGIS FeatureServer layer 'World_Earthquakes' from 'World Earthquakes'. World Earthquakes 2008-2018 with magnitude higher than 2.5

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1efd0f15c3a14a3bbbb5b5b76ba0e255
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/World_Earthquakes/FeatureServer
- Layer: `World_Earthquakes` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
