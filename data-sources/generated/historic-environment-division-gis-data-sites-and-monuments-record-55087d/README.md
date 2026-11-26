# Historic Environment Division GIS Data — Sites and Monuments Record

WorldWideView Rust data-source package for `arcgis.55087d0eacda.l0`.

ArcGIS FeatureServer layer 'Sites and Monuments Record' from 'Historic Environment Division GIS Data'. Northern Ireland Historic Environment Division publicly available GIS datasets. These datasets are updated on a monthly basis and are available from the HED Map Viewer web application. Reflects data taken from internal SQL Server Databases as an authoritative snapshot version. To be used within the Public HED Viewer Application within the Departmen

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55087d0eacda479998b68ed153ef70ce
- Service: https://services2.arcgis.com/BdBkthNLO9mzGAMO/arcgis/rest/services/Historic_Environment_Division_GIS_Data/FeatureServer
- Layer: `Sites and Monuments Record` (`esriGeometryPoint`)
- Owner: `Kerrie.Norton_DFCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
