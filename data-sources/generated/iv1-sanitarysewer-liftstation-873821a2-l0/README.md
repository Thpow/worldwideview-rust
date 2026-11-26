# IV1 Sanitary Sewer — LiftStation

WorldWideView Rust data-source package for `arcgis.873821a21f17.l0`.

ArcGIS FeatureServer layer 'LiftStation' from 'IV1_SanitarySewer'. This is a feature layer containing the basic sanitary sewer infrastructure for the City of Grand Island, Nebraska. This includes mains, manholes, and lift stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=873821a21f174752af81ec206201b2fa
- Service: https://services3.arcgis.com/H1fomogcAqX4720J/arcgis/rest/services/IV1_SanitarySewer/FeatureServer
- Layer: `LiftStation` (`esriGeometryPoint`)
- Owner: `nickn@grandisland.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
