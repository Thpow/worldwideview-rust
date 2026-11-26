# Suggested Bike Routes: Suggested Bike Routes

WorldWideView Rust data-source package for `arcgis.5593cd9ba317.l0`.

ArcGIS FeatureServer layer 'Suggested Bike Routes' from 'Suggested Bike Routes'. The purpose of this dataset is to suggest bike routes to help cyclists navigate Charlotte's street network. The suggested routes have been identified with the assistance of the Bicycle Advisory Committee and experienced Charlotte cyclists.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5593cd9ba31747828a903b96ab64bedc
- Service: https://services.arcgis.com/9Nl857LBlQVyzq54/arcgis/rest/services/Suggested_Bike_Routes/FeatureServer
- Layer: `Suggested Bike Routes` (`esriGeometryPolyline`)
- Owner: `CharlotteNC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
