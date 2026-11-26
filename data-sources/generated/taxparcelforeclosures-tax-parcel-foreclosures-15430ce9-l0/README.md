# Tax Parcel Foreclosures

WorldWideView Rust data-source package for `arcgis.15430ce9b92f.l0`.

ArcGIS FeatureServer layer 'Tax Parcel Foreclosures' from 'TaxParcelForeclosures'. A feature layer view used to store Sheriff Deeds recorded in the Register of Deeds Office and typically used to indicate parcels that are in a foreclosure process.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15430ce9b92f4540a74814a727f92e36
- Service: https://services2.arcgis.com/BGUZsqWI221fvl15/arcgis/rest/services/TaxParcelForeclosures_53ab3c6536464e6abfca1d70fbc27e3c/FeatureServer
- Layer: `Tax Parcel Foreclosures` (`esriGeometryPoint`)
- Owner: `jenkins101`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
