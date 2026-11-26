# Dark Skies Observatories

WorldWideView Rust data-source package for `arcgis.a23b76803a66.l20`.

ArcGIS FeatureServer layer 'Observatories' from 'Dark Skies Observatories'. This point layer displays the available observatories and telescopes to watch the dark skies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a23b76803a6643738cadaac3a65890d0
- Service: https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/Dark_Skies_Observatories/FeatureServer
- Layer: `Observatories` (`esriGeometryPoint`)
- Owner: `TPP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
