# Zoning (SewardGIS)

WorldWideView Rust data-source package for `arcgis.f34f2ccaa47a.l9`.

ArcGIS FeatureServer layer 'Zoning' from 'Zoning'. City of Seward Zoning Map which includes the following zones: Rural Residential (RR), Single Family Residential (R1), Two Family Residential (R2), Multi-Family Residential (R3), Urban Residential (UR), Office Residential (OR), Harbor Commercial (HC), Auto Commercial (AC), Central Business District (CBD), Industrial (I), Institutional (INS), Park (P

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f34f2ccaa47a476ca8d8c4d65aff9718
- Service: https://services3.arcgis.com/h4X8jlnwCsd4eCZt/arcgis/rest/services/ZoningOnline/FeatureServer
- Layer: `Zoning` (`esriGeometryPolygon`)
- Owner: `SewardGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
