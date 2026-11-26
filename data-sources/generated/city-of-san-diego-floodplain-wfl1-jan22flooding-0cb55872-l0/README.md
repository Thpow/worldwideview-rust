# City of San Diego Floodplain — Jan22 Flooding

WorldWideView Rust data-source package for `arcgis.0cb55872465a.l0`.

ArcGIS FeatureServer layer 'Jan22Flooding' from 'City of San Diego Floodplain_WFL1'. Relevant infrastructure for the City of San Diego floodplain manager

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0cb55872465a46e3831e69493581c4b1
- Service: https://services1.arcgis.com/q8sarOko6mCDwiGm/arcgis/rest/services/City_of_San_Diego_Floodplain_WFL1/FeatureServer
- Layer: `Jan22Flooding` (`esriGeometryPoint`)
- Owner: `Ryan.Mcdowell@mbakerintl.com_Baker`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
