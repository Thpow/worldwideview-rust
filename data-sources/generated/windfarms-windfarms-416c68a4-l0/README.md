# WindFarms (LSAFiscal)

WorldWideView Rust data-source package for `arcgis.416c68a4d5d0.l0`.

ArcGIS FeatureServer layer 'WindFarms' from 'WindFarms'. Iowa Wind Farms

- ArcGIS item: https://www.arcgis.com/home/item.html?id=416c68a4d5d047228542b4b3575a9ded
- Service: https://services2.arcgis.com/KhKjlwEBlPJd6v51/arcgis/rest/services/WindFarms/FeatureServer
- Layer: `WindFarms` (`esriGeometryPoint`)
- Owner: `LSAFiscal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
