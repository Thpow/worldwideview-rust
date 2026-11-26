# Parking Pricing Area Zones — TE PAID Parking AREA

WorldWideView Rust data-source package for `arcgis.cb157667411f.l0`.

ArcGIS FeatureServer layer 'TE_PAID_PARKING_AREA' from 'Parking_Pricing_Area_Zones'. This dataset contains information related to Parking pricing area zones and where they apply in the City of Calgary, and their time periods.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb157667411f4d8ea03a63dd506dbf60
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Parking_Pricing_Area_Zones/FeatureServer
- Layer: `TE_PAID_PARKING_AREA` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
