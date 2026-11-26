# countries included

WorldWideView Rust data-source package for `arcgis.cfd353c30299.l0`.

ArcGIS FeatureServer layer 'countries_included' from 'countries_included'. All the countries, included with data for the ones in the ATLANTES Global Palliative Care Observatory. For use in the cartographic section of ATLANTES.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cfd353c30299482f9d08a67f9e2e7704
- Service: https://services6.arcgis.com/XFTrpsr90usgMpgH/arcgis/rest/services/countries_included/FeatureServer
- Layer: `countries_included` (`esriGeometryPolygon`)
- Owner: `dvansteijn_unav`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
