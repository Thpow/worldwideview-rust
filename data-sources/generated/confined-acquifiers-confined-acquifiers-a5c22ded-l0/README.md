# confined acquifiers

WorldWideView Rust data-source package for `arcgis.a5c22dedd749.l0`.

ArcGIS FeatureServer layer 'confined_acquifiers' from 'confined_acquifiers'. This layer provides the boundaries of the groundwater bodies in the study area. The user is able to click on a layer in a location of interest and have access to data relevant to groundwater resources and drilling planning. Attributes are a compilation of data following a remote desk study conducted by Groundwater Relief, a UK based charity providi

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5c22dedd7494963b16d252e05f0cc78
- Service: https://services6.arcgis.com/iQmrDAoJ9p9x6OMg/arcgis/rest/services/confined_acquifiers/FeatureServer
- Layer: `confined_acquifiers` (`esriGeometryPolygon`)
- Owner: `snavarrete_immapusa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
