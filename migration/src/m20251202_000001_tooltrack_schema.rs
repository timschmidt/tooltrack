#![allow(clippy::all)]

use std::borrow::BorrowMut;
use sea_orm_migration::prelude::*;
use loco_rs::schema::*; // gives you table_auto, string_null, pk_auto, etc. :contentReference[oaicite:4]{index=4}

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // requests
        manager
            .create_table(
                table_auto(Requests::Table)
                    .col(pk_auto(Requests::Id).borrow_mut())
                    .col(string_null(Requests::Type).borrow_mut())
                    .col(string_null(Requests::Tool).borrow_mut())
                    .col(string_null(Requests::Workcenter).borrow_mut())
                    .col(string_null(Requests::Originator).borrow_mut())
                    .col(string_null(Requests::Cause).borrow_mut())
                    .col(string_null(Requests::Date).borrow_mut())
                    .col(string_null(Requests::DueDate).borrow_mut())
                    .col(string_null(Requests::Comment).borrow_mut())
                    .col(string_null(Requests::Active).borrow_mut())
                    .to_owned(),
            )
            .await?;

        // services
        manager
            .create_table(
                table_auto(Services::Table)
                    .col(pk_auto(Services::Id).borrow_mut())
                    .col(string_null(Services::Request).borrow_mut())
                    .col(string_null(Services::ServicedBy).borrow_mut())
                    .col(string_null(Services::Date).borrow_mut())
                    .col(string_null(Services::Comment).borrow_mut())
                    .col(string_null(Services::PickUp).borrow_mut())
                    .col(string_null(Services::Delivered).borrow_mut())
                    .col(string_null(Services::Components).borrow_mut())
                    .col(string_null(Services::CheckList).borrow_mut())
                    .col(string_null(Services::Reference).borrow_mut())
                    .col(string_null(Services::Completed).borrow_mut())
                    .to_owned(),
            )
            .await?;

        // users (your domain users, separate from Loco auth users)
        manager
            .create_table(
                table_auto(AppUsers::Table)
                    .col(pk_auto(AppUsers::Id).borrow_mut())
                    .col(string_null(AppUsers::Username).borrow_mut())
                    .col(string_null(AppUsers::Password).borrow_mut())
                    .col(string_null(AppUsers::Comment).borrow_mut())
                    .col(string_null(AppUsers::Role).borrow_mut())
                    .col(string_null(AppUsers::UrlId).borrow_mut())
                    .col(string_null(AppUsers::SessionDate).borrow_mut())
                    .col(string_null(AppUsers::Page).borrow_mut())
                    .col(string_null(AppUsers::PageData).borrow_mut())
                    .to_owned(),
            )
            .await?;

        // tools
        manager
            .create_table(
                table_auto(Tools::Table)
                    .col(pk_auto(Tools::Id).borrow_mut())
                    .col(string_null(Tools::CheckList).borrow_mut())
                    .col(string_null(Tools::Tool).borrow_mut())
                    .col(string_null(Tools::HitsPm).borrow_mut())
                    .col(string_null(Tools::HitsSincePm).borrow_mut())
                    .col(string_null(Tools::Description).borrow_mut())
                    .col(string_null(Tools::Verified).borrow_mut())
                    .col(string_null(Tools::LocationRun).borrow_mut())
                    .col(string_null(Tools::LocationStorage).borrow_mut())
                    .col(string_null(Tools::SizeLeft2right).borrow_mut())
                    .col(string_null(Tools::SizeFront2back).borrow_mut())
                    .col(string_null(Tools::SizeShutHeight).borrow_mut())
                    .col(string_null(Tools::WorkcenterPrimary).borrow_mut())
                    .col(string_null(Tools::WorkcenterSecondary).borrow_mut())
                    .col(string_null(Tools::WeightTop).borrow_mut())
                    .col(string_null(Tools::WeightTotal).borrow_mut())
                    .col(string_null(Tools::Status).borrow_mut())
                    .col(string_null(Tools::TimeSetup).borrow_mut())
                    .col(string_null(Tools::Manufacturer).borrow_mut())
                    .col(string_null(Tools::OperationNumber).borrow_mut())
                    .col(string_null(Tools::AssetNumber).borrow_mut())
                    .col(string_null(Tools::JobNumber).borrow_mut())
                    .col(string_null(Tools::Owner).borrow_mut())
                    .col(string_null(Tools::Tonnage).borrow_mut())
                    .col(string_null(Tools::Spm).borrow_mut())
                    .col(string_null(Tools::MaterialWidth).borrow_mut())
                    .col(string_null(Tools::FeedPitch).borrow_mut())
                    .col(string_null(Tools::ToolCustomer).borrow_mut())
                    .col(string_null(Tools::Notes).borrow_mut())
                    .to_owned(),
            )
            .await?;

        // part_numbers
        manager
            .create_table(
                table_auto(PartNumbers::Table)
                    .col(pk_auto(PartNumbers::Id).borrow_mut())
                    .col(string_null(PartNumbers::PartNumber).borrow_mut())
                    .col(string_null(PartNumbers::Tool).borrow_mut())
                    .to_owned(),
            )
            .await?;

        // causes
        manager
            .create_table(
                table_auto(Causes::Table)
                    .col(pk_auto(Causes::Id).borrow_mut())
                    .col(string_null(Causes::Cause).borrow_mut())
                    .to_owned(),
            )
            .await?;

        // types
        manager
            .create_table(
                table_auto(Types::Table)
                    .col(pk_auto(Types::Id).borrow_mut())
                    .col(string_null(Types::Type).borrow_mut())
                    .to_owned(),
            )
            .await?;

        // workcenters
        manager
            .create_table(
                table_auto(Workcenters::Table)
                    .col(pk_auto(Workcenters::Id).borrow_mut())
                    .col(string_null(Workcenters::Workcenter).borrow_mut())
                    .col(string_null(Workcenters::Comment).borrow_mut())
                    .col(string_null(Workcenters::Make).borrow_mut())
                    .col(string_null(Workcenters::Type).borrow_mut())
                    .col(string_null(Workcenters::Stroke).borrow_mut())
                    .col(string_null(Workcenters::StockThickness).borrow_mut())
                    .col(string_null(Workcenters::StockWidth).borrow_mut())
                    .col(string_null(Workcenters::Spm).borrow_mut())
                    .col(string_null(Workcenters::ShutHeightMin).borrow_mut())
                    .col(string_null(Workcenters::ShutHeightMax).borrow_mut())
                    .col(string_null(Workcenters::ShutHeightPreferred).borrow_mut())
                    .col(string_null(Workcenters::SizeBedFront2back).borrow_mut())
                    .col(string_null(Workcenters::SizeBedLeft2right).borrow_mut())
                    .col(string_null(Workcenters::SizeRamFront2back).borrow_mut())
                    .col(string_null(Workcenters::SizeRamLeft2right).borrow_mut())
                    .col(string_null(Workcenters::FeederStroke).borrow_mut())
                    .col(string_null(Workcenters::FeedLvlPreferred).borrow_mut())
                    .col(string_null(Workcenters::OdMin).borrow_mut())
                    .col(string_null(Workcenters::OdMax).borrow_mut())
                    .col(string_null(Workcenters::IdMin).borrow_mut())
                    .col(string_null(Workcenters::IdMax).borrow_mut())
                    .col(string_null(Workcenters::TonnageMax).borrow_mut())
                    .col(string_null(Workcenters::Exceptions).borrow_mut())
                    .col(string_null(Workcenters::Location).borrow_mut())
                    .to_owned(),
            )
            .await?;

        // photos
        manager
            .create_table(
                table_auto(Photos::Table)
                    .col(pk_auto(Photos::Id).borrow_mut())
                    .col(string_null(Photos::Filename).borrow_mut())
                    .col(string_null(Photos::Comment).borrow_mut())
                    .col(string_null(Photos::Tool).borrow_mut())
                    .col(string_null(Photos::Services).borrow_mut())
                    .col(string_null(Photos::Requests).borrow_mut())
                    .col(string_null(Photos::Workcenters).borrow_mut())
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Drop in reverse-ish order
        manager
            .drop_table(Table::drop().table(Photos::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Workcenters::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Types::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Causes::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(PartNumbers::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Tools::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(AppUsers::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Services::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Requests::Table).to_owned())
            .await?;
        Ok(())
    }
}

#[derive(DeriveIden)]
enum Requests {
    Table,
    Id,
    Type,
    Tool,
    Workcenter,
    Originator,
    Cause,
    Date,
    DueDate,
    Comment,
    Active,
}

#[derive(DeriveIden)]
enum Services {
    Table,
    Id,
    Request,
    ServicedBy,
    Date,
    Comment,
    PickUp,
    Delivered,
    Components,
    CheckList,
    Reference,
    Completed,
}

// "AppUsers" maps to table name "app_users" by default;
// if you *must* have the table name exactly "users", add #[sea_orm(iden = "users")] to `Table`.
#[derive(DeriveIden)]
enum AppUsers {
    Table,
    Id,
    Username,
    Password,
    Comment,
    Role,
    UrlId,
    SessionDate,
    Page,
    PageData,
}

#[derive(DeriveIden)]
enum Tools {
    Table,
    Id,
    CheckList,
    Tool,
    HitsPm,
    HitsSincePm,
    Description,
    Verified,
    LocationRun,
    LocationStorage,
    SizeLeft2right,
    SizeFront2back,
    SizeShutHeight,
    WorkcenterPrimary,
    WorkcenterSecondary,
    WeightTop,
    WeightTotal,
    Status,
    TimeSetup,
    Manufacturer,
    OperationNumber,
    AssetNumber,
    JobNumber,
    Owner,
    Tonnage,
    Spm,
    MaterialWidth,
    FeedPitch,
    ToolCustomer,
    Notes,
}

#[derive(DeriveIden)]
enum PartNumbers {
    Table,
    Id,
    PartNumber,
    Tool,
}

#[derive(DeriveIden)]
enum Causes {
    Table,
    Id,
    Cause,
}

#[derive(DeriveIden)]
enum Types {
    Table,
    Id,
    Type,
}

#[derive(DeriveIden)]
enum Workcenters {
    Table,
    Id,
    Workcenter,
    Comment,
    Make,
    Type,
    Stroke,
    StockThickness,
    StockWidth,
    Spm,
    ShutHeightMin,
    ShutHeightMax,
    ShutHeightPreferred,
    SizeBedFront2back,
    SizeBedLeft2right,
    SizeRamFront2back,
    SizeRamLeft2right,
    FeederStroke,
    FeedLvlPreferred,
    OdMin,
    OdMax,
    IdMin,
    IdMax,
    TonnageMax,
    Exceptions,
    Location,
}

#[derive(DeriveIden)]
enum Photos {
    Table,
    Id,
    Filename,
    Comment,
    Tool,
    Services,
    Requests,
    Workcenters,
}

