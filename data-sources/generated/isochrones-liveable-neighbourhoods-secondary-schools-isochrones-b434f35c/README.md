# Isochrones Liveable Neighbourhoods — Secondary Schools Isochrones

WorldWideView Rust data-source package for `arcgis.b434f35c6e89.l0`.

ArcGIS FeatureServer layer 'Secondary_Schools_Isochrones' from 'Isochrones_Liveable_Neighbourhoods'. 400/800/1200m isochrones for some of the destinations used in Liveable Neighbourhoods Project. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b434f35c6e894d90976b85127f576bae
- Service: https://services2.arcgis.com/Ne8d9gKn5SJ3eAaw/arcgis/rest/services/Isochrones_Liveable_Neighbourhoods/FeatureServer
- Layer: `Secondary_Schools_Isochrones` (`esriGeometryPolygon`)
- Owner: `LN_NRS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
